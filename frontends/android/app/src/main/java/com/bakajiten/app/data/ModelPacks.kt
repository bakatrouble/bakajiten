package com.bakajiten.app.data

import java.io.File

// Handwriting model identity. Mirrors Qt ModelPack.* (single
// source of truth there): the Japanese pack set downloads from
// dl.google.com (plain unauthenticated zips, sha1-verified),
// converts once via the recognizer's convert function into
// network.safetensors (net plus vocab metadata), and the panel
// decodes that bundle offline afterwards.
//
// Catalog facts (pack names, URLs, sha1s, sizes) come from the
// digital-ink-recognition AAR's assets/manifest.json (19.0.0).
// Layout under the model root:
//
//   <root>/ja/recospec              the recognizer spec (converts into the bundle)
//   <root>/ja/network.tflite        the script network (converts into the bundle)
//   <root>/ja/network.safetensors   the converted bundle (net + vocab metadata: what loads)
//   <root>/.zips/<pack>.zip         cached pack zips (sha1-verified)
//
// The word-level language model pack (lm.fst) is not fetched: the
// engine decodes from the net plus the character-class table alone.
//
// ANDROID STATUS: the full pack path is wired here (ModelDownloader:
// consent-gated fetch of MODEL_PACKS, lowercase-sha1 + size verify,
// single-member unzip, atomic install, convert once via the
// recognizer convert function, bundle cached only at
// SAFETENSORS_SIZE). The Dictionaries screen carries the Required
// handwriting row with the same action/progress/status conventions
// as artifacts. No converted-bundle download source exists in the
// data repo (its manifest ships only .bin.gz dictionary artifacts,
// plus the retired templates.bin) — dl.google.com is the source,
// like Qt.

/** One Google pack zip: everything needed to fetch and verify it. */
data class ModelPack(
  val kind: String, // recospec | tflite
  val pack: String, // pack name in Google's catalog
  val url: String, // dl.google.com download URL
  val sha1Hex: String, // lowercase sha1 of the zip
  val zipSize: Long, // zip bytes (download total)
  val memberSuffix: String, // the wanted member ends with this
  val roleFile: String, // installed file name under ja/
  val artifactSize: Long, // extracted member bytes
)

/** The `ja` pack set, in load order (mirrors Qt ModelPacks::packs). */
val MODEL_PACKS = listOf(
  ModelPack(
    kind = "recospec",
    pack = "qrnn_ja_reco_20191217_fst_20190322_recospec_zip",
    url = "https://dl.google.com/handwriting/models/qrnn.ja.reco_20191217.fst_20190322.recospec.zip",
    sha1Hex = "0cc70076bfeaee959e558ca55f0ae079f2fe5f25",
    zipSize = 46002,
    memberSuffix = ".recospec.local",
    roleFile = "recospec",
    artifactSize = 94195,
  ),
  ModelPack(
    kind = "tflite",
    pack = "lstm_japanese_tflite_5x144_tflite_20190523_zip",
    url = "https://dl.google.com/handwriting/models/lstm.japanese.tflite_5x144.tflite.20190523.zip",
    sha1Hex = "fc5c5f0a999635dfabb9bebb7a4834cc1b7f075d",
    zipSize = 3132494,
    memberSuffix = ".tflite",
    roleFile = "network.tflite",
    artifactSize = 4186912,
  ),
)

/** Language tag the apps ship. */
const val MODEL_TAG = "ja"

/** Converted bundle name under the model root (what loads). */
const val SAFETENSORS_NAME = "ja/network.safetensors"

/**
 * Byte length of the converted bundle (mirrors Qt
 * ModelPacks::safetensorsSize, pinned by the recognizer tests'
 * EXPECTED_SAFETENSORS_LEN).
 */
const val SAFETENSORS_SIZE = 16_567_648L

/** Sum of the pack zips (the honest download total). */
fun modelDownloadBytes(): Long = MODEL_PACKS.sumOf { it.zipSize }

object ModelPacks {
  /** Model root: `<dataDir>/mlkit-ink` (mirrors Qt rootDir). */
  fun rootDir(dataDir: File) = File(dataDir, "mlkit-ink")

  /** Installed artifact path for one pack under the model root. */
  fun artifactFile(dataDir: File, pack: ModelPack) =
    File(rootDir(dataDir), "$MODEL_TAG/${pack.roleFile}")

  /** Cached pack-zip path for one pack under the model root. */
  fun zipFile(dataDir: File, pack: ModelPack) =
    File(rootDir(dataDir), ".zips/${pack.pack}.zip")

  /** Converted bundle path (what loads). */
  fun safetensorsFile(dataDir: File) = File(rootDir(dataDir), SAFETENSORS_NAME)

  /**
   * True when the converted bundle is present at its catalog size
   * (sources may come and go; only the bundle loads — mirrors Qt
   * ModelPacks::isCached).
   */
  fun isCached(dataDir: File): Boolean {
    val f = safetensorsFile(dataDir)
    return f.isFile && f.length() == SAFETENSORS_SIZE
  }
}
