package com.bakajiten.app

import com.bakajiten.app.data.ModelDownloader
import com.bakajiten.app.data.ModelPack
import com.bakajiten.app.data.ModelPacks
import com.bakajiten.app.data.ModelStage
import com.bakajiten.app.data.SAFETENSORS_SIZE
import com.bakajiten.app.data.sha1Hex
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.RandomAccessFile
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// Handwriting-model fetch without network: injected zip bytes +
// fake converter. Mirrors the Qt DataDownloader model semantics
// (verify, single-member unzip, atomic install, convert once).
class ModelDownloaderTest {
  private val recospecContent = ByteArray(100) { it.toByte() }
  private val tfliteContent = ByteArray(200) { (it * 3).toByte() }

  private fun zipOf(entries: Map<String, ByteArray>): ByteArray {
    val out = ByteArrayOutputStream()
    ZipOutputStream(out.buffered()).use { z ->
      for ((name, data) in entries) {
        z.putNextEntry(ZipEntry(name))
        z.write(data)
        z.closeEntry()
      }
    }
    return out.toByteArray()
  }

  private fun pack(
    kind: String,
    roleFile: String,
    memberName: String,
    content: ByteArray,
    extra: Map<String, ByteArray> = mapOf("readme.txt" to "x".toByteArray()),
  ): Triple<ModelPack, ByteArray, ByteArray> {
    val zip = zipOf(mapOf(memberName to content) + extra)
    val suffix = "." + memberName.substringAfter('.', memberName)
    val p = ModelPack(
      kind = kind,
      pack = "$kind.zip",
      url = "https://example.invalid/$kind.zip",
      sha1Hex = sha1Hex(zip),
      zipSize = zip.size.toLong(),
      memberSuffix = suffix,
      roleFile = roleFile,
      artifactSize = content.size.toLong(),
    )
    return Triple(p, zip, content)
  }

  private fun dir(): File =
    java.nio.file.Files.createTempDirectory("bakajiten-model-dl").toFile()

  @Test fun sha1IsLowercaseHex() {
    // ASCII "abc" vector (Qt compares lowercase hex the same way).
    assertEquals("a9993e364706816aba3e25717850c26c9cd0d89d", sha1Hex("abc".toByteArray()))
  }

  @Test fun cachedBundleSkipsEverything() {
    val d = dir()
    val (reco, _, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, _, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    val bundle = ModelPacks.safetensorsFile(d)
    bundle.parentFile.mkdirs()
    RandomAccessFile(bundle, "rw").use { it.setLength(SAFETENSORS_SIZE) }
    var fetched = 0
    var converted = 0
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { _, _ -> fetched++; error("must not fetch") },
      convertPacks = { _, _ -> converted++; error("must not convert") },
    )
    runBlocking { dl.download() }
    assertEquals(0, fetched)
    assertEquals(0, converted)
    assertTrue(dl.isCached())
  }

  @Test fun downloadsVerifiesInstallsAndConverts() {
    val d = dir()
    val (reco, recoZip, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, tflZip, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    val fetched = mutableListOf<String>()
    val stages = mutableListOf<ModelStage>()
    val seen = mutableListOf<Triple<String, Long, Long>>()
    var gotTflite: ByteArray? = null
    var gotRecospec: ByteArray? = null
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { pack, onProgress ->
        fetched += pack.kind
        onProgress(0, pack.zipSize)
        onProgress(pack.zipSize, pack.zipSize)
        if (pack.kind == "tflite") tflZip else recoZip
      },
      convertPacks = { tflite, recospec ->
        gotTflite = tflite
        gotRecospec = recospec
        ByteArray(SAFETENSORS_SIZE.toInt()) { 7 }
      },
    )
    runBlocking {
      dl.download(
        onPackProgress = { pack, done, total -> seen += Triple(pack.kind, done, total) },
        onStage = { stages += it },
      )
    }
    assertEquals(listOf("recospec", "tflite"), fetched)
    assertEquals(
      listOf(
        ModelStage.DOWNLOADING, ModelStage.VERIFYING,
        ModelStage.DOWNLOADING, ModelStage.VERIFYING,
        ModelStage.CONVERTING,
      ),
      stages,
    )
    assertTrue(seen.any { it.first == "tflite" && it.second == it.third })
    // Artifacts land with exact contents; convert saw them in kind order.
    assertArrayEquals(recospecContent, ModelPacks.artifactFile(d, reco).readBytes())
    assertArrayEquals(tfliteContent, ModelPacks.artifactFile(d, tfl).readBytes())
    assertArrayEquals(tfliteContent, gotTflite)
    assertArrayEquals(recospecContent, gotRecospec)
    assertTrue(dl.isCached())
    assertEquals(SAFETENSORS_SIZE, dl.cachedBytes())
  }

  @Test fun badZipSizeFailsCleanAndRetries() {
    val d = dir()
    val (reco, recoZip, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, tflZip, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    var good = false
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { pack, _ ->
        if (pack.kind == "tflite" && !good) "short".toByteArray()
        else if (pack.kind == "tflite") tflZip
        else recoZip
      },
      convertPacks = { _, _ -> ByteArray(SAFETENSORS_SIZE.toInt()) },
    )
    val err = runCatching { runBlocking { dl.download() } }.exceptionOrNull()
    assertTrue("expected size mismatch, got $err", err?.message?.contains("size mismatch") == true)
    assertFalse(ModelPacks.artifactFile(d, tfl).exists())
    assertFalse(dl.isCached())
    // Retry re-downloads cleanly (no residue from the bad attempt).
    good = true
    runBlocking { dl.download() }
    assertTrue(dl.isCached())
  }

  @Test fun badShaFailsAndInstallsNothing() {
    val d = dir()
    val (reco, recoZip, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, _, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    val evil = recoZip.copyOf().also { it[10] = (it[10] + 1).toByte() }
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { pack, _ -> if (pack.kind == "recospec") evil else error("unreached") },
      convertPacks = { _, _ -> error("must not convert") },
    )
    val err = runCatching { runBlocking { dl.download() } }.exceptionOrNull()
    assertTrue("expected checksum mismatch, got $err", err?.message?.contains("checksum mismatch") == true)
    assertFalse(ModelPacks.artifactFile(d, reco).exists())
    assertFalse(dl.isCached())
  }

  @Test fun memberSelectionNeedsExactlyOne() {
    val d = dir()
    val content = "data".toByteArray()
    val (reco, _, _) = pack("recospec", "recospec", "x.recospec.local", content)
    // No member with the suffix.
    val lonelyZip = zipOf(mapOf("other.bin" to content))
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco.copy(zipSize = lonelyZip.size.toLong(), sha1Hex = sha1Hex(lonelyZip))),
      fetchZip = { _, _ -> lonelyZip },
      convertPacks = { _, _ -> error("must not convert") },
    )
    val none = runCatching { runBlocking { dl.download() } }.exceptionOrNull()
    assertTrue("expected no-member error, got $none", none?.message?.contains("no *.recospec.local member") == true)
    // Two members with the suffix.
    val dupeZip = zipOf(mapOf("a.recospec.local" to content, "b.recospec.local" to content))
    val dl2 = ModelDownloader(
      dataDir = d,
      packs = listOf(reco.copy(zipSize = dupeZip.size.toLong(), sha1Hex = sha1Hex(dupeZip))),
      fetchZip = { _, _ -> dupeZip },
      convertPacks = { _, _ -> error("must not convert") },
    )
    val dupe = runCatching { runBlocking { dl2.download() } }.exceptionOrNull()
    assertTrue("expected ambiguous-member error, got $dupe", dupe?.message?.contains("more than one") == true)
    assertFalse(dl2.isCached())
  }

  @Test fun memberSizeMismatchInstallsNothing() {
    val d = dir()
    val (reco, recoZip, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val forged = reco.copy(artifactSize = recospecContent.size + 1L)
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(forged),
      fetchZip = { _, _ -> recoZip },
      convertPacks = { _, _ -> error("must not convert") },
    )
    val err = runCatching { runBlocking { dl.download() } }.exceptionOrNull()
    assertTrue("expected member size error, got $err", err?.message?.contains("member size mismatch") == true)
    assertFalse(ModelPacks.artifactFile(d, reco).exists())
  }

  @Test fun installedArtifactsAreNotRefetched() {
    val d = dir()
    val (reco, _, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, tflZip, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    ModelPacks.artifactFile(d, reco).let {
      it.parentFile.mkdirs()
      it.writeBytes(recospecContent)
    }
    val fetched = mutableListOf<String>()
    var gotTflite: ByteArray? = null
    var gotRecospec: ByteArray? = null
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { pack, _ ->
        fetched += pack.kind
        tflZip
      },
      convertPacks = { tflite, recospec ->
        gotTflite = tflite
        gotRecospec = recospec
        ByteArray(SAFETENSORS_SIZE.toInt())
      },
    )
    runBlocking { dl.download() }
    assertEquals(listOf("tflite"), fetched)
    assertArrayEquals(tfliteContent, gotTflite)
    assertArrayEquals(recospecContent, gotRecospec)
    assertTrue(dl.isCached())
  }

  @Test fun convertFailureSurfacesCleanlyAndCachesSources() {
    val d = dir()
    val (reco, recoZip, _) = pack("recospec", "recospec", "x.recospec.local", recospecContent)
    val (tfl, tflZip, _) = pack("tflite", "network.tflite", "net.tflite", tfliteContent)
    val zips = mapOf("recospec" to recoZip, "tflite" to tflZip)
    var fetched = 0
    var failConvert = true
    val dl = ModelDownloader(
      dataDir = d,
      packs = listOf(reco, tfl),
      fetchZip = { pack, _ ->
        fetched++
        zips[pack.kind] ?: error("no zip")
      },
      convertPacks = { _, _ ->
        if (failConvert) throw RuntimeException("nope")
        ByteArray(SAFETENSORS_SIZE.toInt())
      },
    )
    val err = runCatching { runBlocking { dl.download() } }.exceptionOrNull()
    assertTrue("expected convert error, got $err", err?.message?.contains("could not convert") == true)
    assertFalse(dl.isCached())
    // Sources landed, so retry skips every fetch and converts.
    failConvert = false
    val before = fetched
    runBlocking { dl.download() }
    assertEquals(before, fetched)
    assertTrue(dl.isCached())
  }

  @Test fun deleteRemovesTheModelRoot() {
    val d = dir()
    val root = ModelPacks.rootDir(d)
    // Nothing to remove: no-op success (mirrors DataManager.delete).
    assertTrue(ModelDownloader(d).delete())
    root.resolve("ja").mkdirs()
    root.resolve("ja/network.safetensors").writeText("x")
    assertTrue(ModelDownloader(d).delete())
    assertFalse(root.exists())
  }

  @Test fun cachedBytesNullWhenMissing() {
    val dl = ModelDownloader(dir())
    assertFalse(dl.isCached())
    assertEquals(null, dl.cachedBytes())
  }
}
