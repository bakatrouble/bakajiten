package com.bakajiten.app.ui.components

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import com.bakajiten.app.data.RustKana

// IME field state (Qt KanaInput parity): the buffer holds
// display-domain text (converted kana plus the raw pending run at
// the cursor). Typing converts per edit on the maximal trailing
// ASCII [A-Za-z'-] run ending at the edit point — never the whole
// buffer — and rendering shows the buffer verbatim (re-deriving it
// would commit a mid-line pending mora, since batch conversion
// always settles mid-string romaji). Backspace deletes natively and
// the buffer re-syncs; only conversion keystrokes and backspace land
// while the run at the cursor is pending. External query changes
// (candidate picks through the ViewModel, scope switches) resync
// the buffer. Conversion itself lives in Rust; the mechanics stay
// here over injected fns (previews pass canned text and never type).

class KanaFieldState(
  initialRaw: String,
  private val displayFn: (String) -> String = RustKana::display,
  private val pendingFn: (String) -> Boolean = RustKana::hasPending,
) {
  var raw by mutableStateOf(initialRaw)
    private set
  var selection by mutableStateOf(TextRange(initialRaw.length))
    private set

  // Verbatim render: conversion already happened per edit, so
  // re-deriving would wrongly commit a mid-line pending run.
  fun display(@Suppress("UNUSED_PARAMETER") meaning: Boolean): String = raw

  fun field(meaning: Boolean): TextFieldValue = TextFieldValue(display(meaning), selection)

  fun pendingAt(cursor: Int): Boolean = isPendingAt(raw, cursor, pendingFn)

  fun onInput(value: TextFieldValue, meaning: Boolean, onRaw: (String) -> Unit) {
    if (meaning) {
      raw = value.text
      selection = value.selection
      onRaw(raw)
      return
    }
    if (value.text == raw) {
      selection = value.selection
      return
    }
    val edit = applyKanaEdit(raw, value, displayFn, pendingFn) ?: return
    raw = edit.raw
    selection = edit.selection
    if (!isPendingAt(raw, selection.start.coerceIn(0, raw.length), pendingFn)) {
      onRaw(raw)
    }
  }

  fun insertChar(ch: String, meaning: Boolean, onRaw: (String) -> Unit) {
    val disp = display(meaning)
    val start = selection.start.coerceIn(0, disp.length)
    val end = selection.end.coerceIn(0, disp.length)
    raw = disp.replaceRange(start, end, ch)
    val shown = display(meaning)
    selection = TextRange((start + ch.length).coerceAtMost(shown.length))
    onRaw(raw)
  }

  fun syncExternal(query: String) {
    if (query != raw) {
      raw = query
      selection = TextRange(query.length)
    }
  }
}

/** Reconciled edit: the new buffer plus where to place the cursor. */
internal data class KanaEdit(val raw: String, val selection: TextRange)

internal fun isKanaConversionKey(c: Char): Boolean =
  (c.code < 128 && c.isLetter()) || c == '-' || c == '/'

internal fun isKanaRunChar(c: Char): Boolean =
  (c.code < 128 && c.isLetter()) || c == '-' || c == '\''

internal fun kanaRunStart(text: String, cursor: Int): Int {
  var s = cursor.coerceIn(0, text.length)
  while (s > 0 && isKanaRunChar(text[s - 1])) s -= 1
  return s
}

internal fun isPendingAt(raw: String, cursor: Int, pending: (String) -> Boolean): Boolean {
  val c = cursor.coerceIn(0, raw.length)
  val s = kanaRunStart(raw, c)
  return s < c && pending(raw.substring(s, c))
}

/**
 * Reconcile one field edit (Qt KanaInput parity): single
 * convertible insertions extend the trailing ASCII run at the edit
 * point (`あn` + `a` → `あな`) and place the cursor after the
 * converted head; single-char selection replaces drop the range
 * first, then convert at the drop point. Deletions, pastes and
 * multi-char IME commits land literally. Single non-convertible
 * insertions and replaces at a pending run return null (modal
 * swallow — the caller keeps buffer and cursor, so the field snaps
 * back). Null never means "no change" for any other shape.
 */
internal fun applyKanaEdit(
  raw: String,
  value: TextFieldValue,
  display: (String) -> String,
  pending: (String) -> Boolean,
): KanaEdit? {
  val newText = value.text
  if (newText == raw) return null
  val prefixLen = raw.commonPrefixWith(newText).length
  val oldTail = raw.substring(prefixLen)
  val newTail = newText.substring(prefixLen)
  val suffixLen = oldTail.commonSuffixWith(newTail).length
  val removed = oldTail.substring(0, oldTail.length - suffixLen)
  val inserted = newTail.substring(0, newTail.length - suffixLen)
  val at = prefixLen

  if (removed.isEmpty() && inserted.isNotEmpty() && inserted.all(::isKanaConversionKey)) {
    // Typing (single keys, gesture words, autocomplete, test input):
    // extend the trailing ASCII run at the edit point with the whole
    // insertion (`あn` + `a` → `あな`, `""` + `taberu` → `たべる`).
    val s = kanaRunStart(raw, at)
    val run = raw.substring(s, at) + inserted.lowercase()
    val conv = display(run)
    val next = raw.substring(0, s) + conv + raw.substring(at)
    return KanaEdit(next, TextRange(s + conv.length))
  }
  if (removed.isEmpty() && inserted.length == 1) {
    // Modal gate: arrows/space/return wait for the mora to settle.
    if (isPendingAt(raw, at, pending)) return null
    return KanaEdit(newText, value.selection)
  }
  if (removed.isNotEmpty() && inserted.isEmpty()) {
    // Backspace / cut / selection delete: native already removed
    // whole display chars; re-sync the buffer.
    return KanaEdit(newText, value.selection)
  }
  if (removed.isNotEmpty() && inserted.isNotEmpty() && inserted.all(::isKanaConversionKey)) {
    val end = at + removed.length
    if (isPendingAt(raw, at, pending) || isPendingAt(raw, end, pending)) return null
    val base = raw.substring(0, at) + raw.substring(end)
    val s = kanaRunStart(base, at)
    val run = base.substring(s, at) + inserted.lowercase()
    val conv = display(run)
    val next = base.substring(0, s) + conv + base.substring(at)
    return KanaEdit(next, TextRange(s + conv.length))
  }
  if (removed.isNotEmpty() && inserted.isNotEmpty()) {
    return KanaEdit(newText, value.selection)
  }
  return KanaEdit(newText, value.selection)
}
