package com.bakajiten.app.data

import java.io.ByteArrayOutputStream
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.zip.ZipInputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// Handwriting-model fetch: the dl.google.com pack catalog in
// ModelPacks (plain unauthenticated zips), verified and converted
// on-device. Mirrors the Qt DataDownloader model path (sha1 +
// size verify, single-member unzip, atomic install, convert once
// into the bundle the recognizer loads) and the DataManager
// conventions (nothing downloads without a tap — the screen calls
// download(); failures are IllegalStates surfaced as row errors).
//
// Deliberate deviation: pack zips are NOT persisted (Qt keeps
// verified zips under `.zips/` for re-unpack). Installed artifacts
// are the cache: present at catalog size means no download, and a
// failed attempt leaves no residue, so retry re-downloads cleanly.

/** Download stage for the handwriting row (null = idle). */
enum class ModelStage { DOWNLOADING, VERIFYING, CONVERTING }

class ModelDownloader(
  private val dataDir: File,
  private val packs: List<ModelPack> = MODEL_PACKS,
  private val fetchZip: suspend (pack: ModelPack, onProgress: (done: Long, total: Long) -> Unit) -> ByteArray =
    { pack, onProgress -> fetchPackZip(pack, onProgress) },
  private val convertPacks: (tflite: ByteArray, recospec: ByteArray) -> ByteArray =
    RustRecognizerBackend::convertModel,
) {
  /** True when the converted bundle is present at catalog size (only the bundle loads). */
  fun isCached(): Boolean = ModelPacks.isCached(dataDir)

  /** Saved bundle size in bytes (null when not downloaded). */
  fun cachedBytes(): Long? = ModelPacks.safetensorsFile(dataDir).takeIf { it.isFile }?.length()

  /** Download + verify + convert + install the Japanese pack set. No-op when already cached. */
  suspend fun download(
    onPackProgress: (pack: ModelPack, done: Long, total: Long) -> Unit = { _, _, _ -> },
    onStage: (ModelStage) -> Unit = {},
  ): Unit = withContext(Dispatchers.IO) {
    if (isCached()) return@withContext
    for (pack in packs) {
      installPack(pack, onPackProgress, onStage)
    }
    onStage(ModelStage.CONVERTING)
    fun source(kind: String): ByteArray {
      val pack = packs.firstOrNull { it.kind == kind }
        ?: throw IllegalStateException("handwriting sources are missing")
      val file = ModelPacks.artifactFile(dataDir, pack)
      if (!file.isFile) throw IllegalStateException("handwriting sources are missing")
      return file.readBytes()
    }
    val bundle = try {
      convertPacks(source("tflite"), source("recospec"))
    } catch (e: Exception) {
      throw IllegalStateException("could not convert the handwriting model: ${e.message}")
    }
    atomicWrite(ModelPacks.safetensorsFile(dataDir), bundle)
    if (!isCached()) throw IllegalStateException("converted bundle failed verification")
  }

  /** Remove the whole model root (zips, sources, bundle). */
  fun delete(): Boolean {
    val root = ModelPacks.rootDir(dataDir)
    return !root.exists() || root.deleteRecursively()
  }

  private suspend fun installPack(
    pack: ModelPack,
    onPackProgress: (pack: ModelPack, done: Long, total: Long) -> Unit,
    onStage: (ModelStage) -> Unit,
  ) {
    val dest = ModelPacks.artifactFile(dataDir, pack)
    // Installed at catalog size: never re-downloaded (Qt skip).
    if (dest.isFile && dest.length() == pack.artifactSize) return
    onStage(ModelStage.DOWNLOADING)
    val zip = fetchZip(pack) { done, total -> onPackProgress(pack, done, total) }
    onStage(ModelStage.VERIFYING)
    if (zip.size.toLong() != pack.zipSize) {
      throw IllegalStateException("size mismatch for ${pack.pack}")
    }
    if (sha1Hex(zip) != pack.sha1Hex) {
      throw IllegalStateException("checksum mismatch for ${pack.pack}")
    }
    val member = selectMember(zip, pack)
    if (member.size.toLong() != pack.artifactSize) {
      throw IllegalStateException("member size mismatch in ${pack.pack}")
    }
    atomicWrite(dest, member)
  }

  /** Single wanted zip member (by suffix); throws when none or ambiguous. */
  private fun selectMember(zip: ByteArray, pack: ModelPack): ByteArray {
    val hits = mutableListOf<ByteArray>()
    ZipInputStream(zip.inputStream().buffered()).use { entries ->
      while (true) {
        val entry = entries.nextEntry ?: break
        if (!entry.isDirectory && entry.name.endsWith(pack.memberSuffix)) {
          hits += entries.readBytes()
        }
        entries.closeEntry()
      }
    }
    if (hits.size != 1) {
      val reason = if (hits.isEmpty()) "no *${pack.memberSuffix} member in ${pack.pack}"
      else "more than one wanted member in ${pack.pack}"
      throw IllegalStateException(reason)
    }
    return hits.single()
  }

  /** Write bytes atomically (`.part` + rename); residue removed on failure. */
  private fun atomicWrite(dest: File, bytes: ByteArray) {
    dest.parentFile?.mkdirs()
    val tmp = File(dest.parentFile, "${dest.name}.part")
    try {
      tmp.writeBytes(bytes)
      if (dest.exists() && !dest.delete()) throw IllegalStateException("cannot replace ${dest.name}")
      if (!tmp.renameTo(dest)) throw IllegalStateException("cannot install ${dest.name}")
    } catch (e: Exception) {
      tmp.delete()
      throw e
    }
  }
}

fun sha1Hex(bytes: ByteArray): String {
  val digest = MessageDigest.getInstance("SHA-1")
  return digest.digest(bytes).joinToString("") { "%02x".format(it) }
}

/** Plain GET for one pack zip (mirrors DataManager transports). */
suspend fun fetchPackZip(
  pack: ModelPack,
  onProgress: (done: Long, total: Long) -> Unit = { _, _ -> },
): ByteArray = withContext(Dispatchers.IO) {
  val conn = URL(pack.url).openConnection() as HttpURLConnection
  conn.connectTimeout = 15_000
  conn.readTimeout = 60_000
  conn.setRequestProperty("User-Agent", "bakajiten-android")
  try {
    val total = conn.contentLengthLong.takeIf { it > 0 } ?: pack.zipSize
    val buf = ByteArray(256 * 1024)
    val out = ByteArrayOutputStream()
    conn.inputStream.use { input ->
      var done = 0L
      while (true) {
        val n = input.read(buf)
        if (n < 0) break
        out.write(buf, 0, n)
        done += n
        onProgress(done, total)
      }
    }
    return@withContext out.toByteArray()
  } finally {
    conn.disconnect()
  }
}
