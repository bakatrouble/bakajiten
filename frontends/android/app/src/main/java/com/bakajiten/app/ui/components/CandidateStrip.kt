package com.bakajiten.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.bakajiten.app.data.Candidate
import com.bakajiten.app.data.FakeRecognizerBackend
import com.bakajiten.app.data.StrokePoint
import com.bakajiten.app.theme.BakajitenTheme

// Horizontal candidate strip: one tappable chip per hypothesis.
// The mlkit engine decodes whole text (kana and kanji alike, no
// script flag), so every cell looks the same.

@Composable
fun CandidateStrip(
  candidates: List<Candidate>,
  onPick: (String) -> Unit,
  modifier: Modifier = Modifier,
) {
  Box(
    modifier.fillMaxWidth().testTag("candidateStrip"),
    contentAlignment = Alignment.Center,
  ) {
    if (candidates.isEmpty()) {
      // Empty strip keeps its full chip height with a notice.
      Text(
        "No candidates",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.height(48.dp).wrapContentHeight(Alignment.CenterVertically),
      )
    } else {
      LazyRow(Modifier.fillMaxWidth()) {
        itemsIndexed(candidates, key = { i, c -> "$i:${c.text}" }) { _, c ->
          CandidateChip(c, onPick)
        }
      }
    }
  }
}

@Composable
private fun CandidateChip(c: Candidate, onPick: (String) -> Unit) {
  // AssistChip exposes no content padding; a Surface chip keeps
  // the look with tight glyph padding.
  Surface(
    onClick = { onPick(c.text) },
    shape = RoundedCornerShape(8.dp),
    color = Color.Transparent,
    contentColor = MaterialTheme.colorScheme.onSurface,
    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
    modifier = Modifier.padding(end = 2.dp).size(48.dp).testTag("candidate${c.text}"),
  ) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxSize()) {
      Text(
        c.text,
        style = MaterialTheme.typography.titleLarge,
      )
    }
  }
}

@Preview(showBackground = true)
@Composable
private fun CandidateStripPreview() {
  val backend = FakeRecognizerBackend()
  val pen = listOf(listOf(StrokePoint(10f, 10f), StrokePoint(200f, 200f)))
  BakajitenTheme {
    CandidateStrip(candidates = backend.recognize(pen, 5), onPick = {})
  }
}
