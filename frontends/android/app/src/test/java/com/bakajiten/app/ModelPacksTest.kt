package com.bakajiten.app

import com.bakajiten.app.data.MODEL_PACKS
import com.bakajiten.app.data.ModelPacks
import com.bakajiten.app.data.SAFETENSORS_SIZE
import com.bakajiten.app.data.modelDownloadBytes
import java.io.File
import java.io.RandomAccessFile
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// Handwriting model identity (Qt-mirrored catalog): pure file
// checks, no natives, no network.
class ModelPacksTest {
  @Test fun catalogMatchesQtPackTable() {
    assertEquals(listOf("recospec", "tflite"), MODEL_PACKS.map { it.kind })
    assertEquals(
      "https://dl.google.com/handwriting/models/qrnn.ja.reco_20191217.fst_20190322.recospec.zip",
      MODEL_PACKS[0].url,
    )
    assertEquals(
      "https://dl.google.com/handwriting/models/lstm.japanese.tflite_5x144.tflite.20190523.zip",
      MODEL_PACKS[1].url,
    )
    assertEquals(46002L + 3132494L, modelDownloadBytes())
    assertEquals(16_567_648L, SAFETENSORS_SIZE)
  }

  @Test fun bundleLoadsOnlyAtCatalogSize() {
    val dir = Files.tempDir()
    assertFalse(ModelPacks.isCached(dir))
    val bundle = ModelPacks.safetensorsFile(dir)
    assertEquals(File(dir, "mlkit-ink/ja/network.safetensors").path, bundle.path)
    // Short file: not a converted bundle.
    bundle.parentFile.mkdirs()
    bundle.writeText("not a bundle")
    assertFalse(ModelPacks.isCached(dir))
    // Exact catalog size (sparse): cached. Content is the
    // recognizer's problem (invalid bytes fail at load).
    RandomAccessFile(bundle, "rw").use { it.setLength(SAFETENSORS_SIZE) }
    assertTrue(ModelPacks.isCached(dir))
  }
}

private object Files {
  fun tempDir(): File =
    java.nio.file.Files.createTempDirectory("bakajiten-model").toFile()
}
