package com.bakajiten.app

import com.bakajiten.app.data.AppSettings
import com.bakajiten.app.data.DictEntry
import com.bakajiten.app.data.DictKanjiElement
import com.bakajiten.app.data.DictReadingElement
import com.bakajiten.app.data.DictSense
import com.bakajiten.app.data.RustShaping
import com.bakajiten.app.data.SearchMode
import com.bakajiten.app.state.searchModeFor
import org.junit.Assert.assertEquals
import org.junit.Test

// Heading/reading preference follows the query edge through the
// real engine (ports of the libdict prefer_*_prefers_matched_edge
// tests): exact matches win in every mode, then the anchored
// edge, then the first containing form.
class PreferTest {
  private fun entry(kanji: List<String>, readings: List<String>) = DictEntry(
    heading = kanji.firstOrNull() ?: "",
    reading = readings.firstOrNull() ?: "",
    senses = listOf(
      DictSense(
        pos = emptyList(),
        field = emptyList(),
        misc = emptyList(),
        glosses = listOf("to eat"),
        xref = emptyList(),
        ant = emptyList(),
        stagk = emptyList(),
        stagr = emptyList(),
        info = emptyList(),
        sources = emptyList(),
      ),
    ),
    kanji = kanji.map { DictKanjiElement(it, emptyList(), emptyList()) },
    readings = readings.map { DictReadingElement(it, false, emptyList(), emptyList(), emptyList()) },
    isName = false,
    entSeq = 1,
    jlpt = 0,
  )

  @Test fun modesThreadFromToggles() {
    assertEquals(SearchMode.MIDDLE, searchModeFor(AppSettings(prefix = true, suffix = true)))
    assertEquals(SearchMode.PREFIX, searchModeFor(AppSettings(prefix = true, suffix = false)))
    assertEquals(SearchMode.SUFFIX, searchModeFor(AppSettings(prefix = false, suffix = true)))
    assertEquals(SearchMode.EXACT, searchModeFor(AppSettings(prefix = false, suffix = false)))
  }

  @Test fun emptyQueryFallsBackToDefaults() {
    val e = entry(listOf("食べる"), listOf("たべる"))
    assertEquals("食べる", RustShaping.preferKeb(e, "", SearchMode.PREFIX))
    assertEquals("たべる", RustShaping.preferReb(e, "", SearchMode.PREFIX))
    assertEquals("食べる", RustShaping.preferKeb(e, "べる", SearchMode.MIDDLE))
  }

  @Test fun exactReadingWinsEveryMode() {
    val modes = listOf(SearchMode.EXACT, SearchMode.PREFIX, SearchMode.SUFFIX, SearchMode.MIDDLE)
    val e = entry(listOf("x"), listOf("そと", "と")).copy(reading = "そと")
    for (m in modes) assertEquals("と", RustShaping.preferReb(e, "と", m))
  }

  @Test fun prefixAnchorsReadingAtStart() {
    val e = entry(listOf("x"), listOf("にわとり", "とり")).copy(reading = "にわとり")
    assertEquals("とり", RustShaping.preferReb(e, "と", SearchMode.PREFIX))
    assertEquals("にわとり", RustShaping.preferReb(e, "と", SearchMode.MIDDLE))
  }

  @Test fun suffixAnchorsReadingAtEnd() {
    val e = entry(listOf("x"), listOf("あと", "とり")).copy(reading = "あと")
    assertEquals("あと", RustShaping.preferReb(e, "と", SearchMode.SUFFIX))
    val e2 = entry(listOf("x"), listOf("にわとり", "ほかほか")).copy(reading = "にわとり")
    assertEquals("にわとり", RustShaping.preferReb(e2, "と", SearchMode.PREFIX))
    assertEquals("にわとり", RustShaping.preferReb(e2, "", SearchMode.PREFIX))
  }

  @Test fun kebPrefersMatchedEdge() {
    val e = entry(listOf("日本食", "食物"), listOf("しょく")).copy(heading = "日本食")
    assertEquals("食物", RustShaping.preferKeb(e, "食", SearchMode.PREFIX))
    val e2 = entry(listOf("日本食", "食物", "食"), listOf("しょく")).copy(heading = "日本食")
    assertEquals("食", RustShaping.preferKeb(e2, "食", SearchMode.PREFIX))
    assertEquals("日本食", RustShaping.preferKeb(e2, "", SearchMode.PREFIX))
  }
}
