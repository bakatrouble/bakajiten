// Application-wide glyph fallback per script (Qt 6.8+
// QFontDatabase API, not exposed by qtbridge). The UI keeps its
// own family; glyphs it lacks (kana, kanji, Hangul) come from the
// downloaded fonts instead of the system fallback chain.

#include <QChar>
#include <QFontDatabase>
#include <QString>
#include <QStringList>

namespace {

QStringList families(const char *newlineSeparated) {
    const QString text = QString::fromUtf8(newlineSeparated ? newlineSeparated : "");
    return text.isEmpty() ? QStringList() : text.split(QLatin1Char('\n'), Qt::SkipEmptyParts);
}

} // namespace

extern "C" {
// `japanese` and `hangul` are UTF-8, newline-separated family lists
// (first wins); empty clears the override. Call on the GUI thread
// after the application exists.
void bj_set_script_fallbacks(const char *japanese, const char *hangul) {
    const QStringList ja = families(japanese);
    for (QChar::Script script :
         {QChar::Script_Han, QChar::Script_Hiragana, QChar::Script_Katakana}) {
        QFontDatabase::setApplicationFallbackFontFamilies(script, ja);
    }
    QFontDatabase::setApplicationFallbackFontFamilies(QChar::Script_Hangul, families(hangul));
}
} // extern "C"
