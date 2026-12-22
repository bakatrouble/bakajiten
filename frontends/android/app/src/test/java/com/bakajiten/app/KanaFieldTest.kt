package com.bakajiten.app

import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import com.bakajiten.app.ui.components.KanaFieldState
import org.junit.Assert.assertEquals
import org.junit.Test

// Cursor-aware IME field (Qt KanaInput parity): the buffer holds
// display-domain text, typing converts per edit on the run at the
// cursor, picks insert at the cursor replacing any selection and
// advance past the inserted text.

class KanaFieldTest {
  private fun input(f: KanaFieldState, newText: String, cursor: Int = newText.length): String {
    var queried = "<none>"
    f.onInput(TextFieldValue(newText, TextRange(cursor)), false) { queried = it }
    return queried
  }

  @Test fun typingConvertsThroughBuffer() {
    val f = KanaFieldState("")
    assertEquals("<none>", input(f, "t"))
    assertEquals("t", f.raw)
    assertEquals("た", input(f, "ta"))
    assertEquals("た", f.raw)
    assertEquals("た", f.display(false))
    assertEquals(TextRange(1), f.selection)
  }

  @Test fun pendingParksQueryUntilSettled() {
    val f = KanaFieldState("")
    var queried = "<none>"
    f.onInput(TextFieldValue("n"), false) { queried = it }
    assertEquals("n", f.raw)
    assertEquals("<none>", queried)
    f.onInput(TextFieldValue("na"), false) { queried = it }
    assertEquals("な", f.raw)
    assertEquals("な", queried)
  }

  @Test fun midLineNStaysPendingUntilVowel() {
    val f = KanaFieldState("ああ")
    assertEquals("<none>", input(f, "あnあ", 2))
    assertEquals("あnあ", f.raw)
    assertEquals(TextRange(2), f.selection)
    assertEquals("あなあ", input(f, "あnaあ", 3))
    assertEquals("あなあ", f.raw)
    assertEquals(TextRange(2), f.selection)
  }

  @Test fun slashSettlesPendingRun() {
    val f = KanaFieldState("")
    input(f, "n")
    assertEquals("ん・", input(f, "n/"))
    assertEquals("ん・", f.raw)
  }

  @Test fun selectionOnlyChangeKeepsRaw() {
    val f = KanaFieldState("たべる")
    var queried = ""
    f.onInput(TextFieldValue("たべる", TextRange(1, 3)), false) { queried = it }
    assertEquals("たべる", f.raw)
    assertEquals("", queried)
    assertEquals(TextRange(1, 3), f.selection)
  }

  @Test fun insertCharReplacesSelectionAndAdvances() {
    val f = KanaFieldState("たべる")
    var queried = ""
    f.onInput(TextFieldValue("たべる", TextRange(1, 3)), false) {}
    f.insertChar("あ", false) { queried = it }
    assertEquals("たあ", f.raw)
    assertEquals("たあ", f.display(false))
    assertEquals(TextRange(2), f.selection)
    assertEquals("たあ", queried)
  }

  @Test fun insertCharAppendsAtEndCursor() {
    val f = KanaFieldState("た")
    var queried = ""
    f.insertChar("べ", false) { queried = it }
    assertEquals("たべ", f.raw)
    assertEquals(TextRange(2), f.selection)
    assertEquals("たべ", queried)
  }

  @Test fun syncExternalResetsBuffer() {
    val f = KanaFieldState("taberu")
    f.syncExternal("taberu")
    assertEquals(TextRange(6), f.selection)
    f.syncExternal("みず")
    assertEquals("みず", f.raw)
    assertEquals(TextRange(2), f.selection)
  }

  @Test fun midStringEditConvertsInPlace() {
    // Typed in the middle: the run at the edit point converts and
    // the cursor follows the converted head instead of jumping.
    val f = KanaFieldState("たべる")
    assertEquals("<none>", input(f, "たkべる", 2))
    assertEquals("たkべる", f.raw)
    assertEquals(TextRange(2), f.selection)
    assertEquals("たかべる", input(f, "たkaべる", 3))
    assertEquals("たかべる", f.raw)
    assertEquals(TextRange(2), f.selection)
  }

  @Test fun backspaceResyncsWholeChar() {
    val f = KanaFieldState("たべる")
    assertEquals("たべ", input(f, "たべ", 2))
    assertEquals("たべ", f.raw)
  }

  @Test fun modalSwallowsSpaceWhilePending() {
    val f = KanaFieldState("")
    input(f, "s")
    // Space at the pending run is swallowed: buffer, cursor and
    // query all stay put, so the mora can still settle.
    assertEquals("<none>", input(f, "s ", 2))
    assertEquals("s", f.raw)
    assertEquals(TextRange(1), f.selection)
    assertEquals("さ", input(f, "sa", 2))
  }

  @Test fun meaningModePassesThrough() {
    val f = KanaFieldState("")
    var queried = ""
    f.onInput(TextFieldValue("eat food", TextRange(8)), true) { queried = it }
    assertEquals("eat food", f.raw)
    assertEquals("eat food", queried)
    f.insertChar("!", true) { queried = it }
    assertEquals("eat food!", f.raw)
    assertEquals("eat food!", queried)
  }
}
