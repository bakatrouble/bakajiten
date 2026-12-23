// Application-wide glyph fallback per script (Qt 6.8+
// QFontDatabase API, not exposed by qtbridge). The UI keeps its
// own family; glyphs it lacks (kana, kanji, Hangul) come from the
// downloaded fonts instead of the system fallback chain.

#include <QChar>
#include <QFont>
#include <QFontDatabase>
#include <QFontMetricsF>
#include <QGuiApplication>
#include <QByteArray>
#include <QString>
#include <QStringList>

#include <cstring>

namespace {

QStringList families(const char *newlineSeparated) {
    const QString text = QString::fromUtf8(newlineSeparated ? newlineSeparated : "");
    return text.isEmpty() ? QStringList() : text.split(QLatin1Char('\n'), Qt::SkipEmptyParts);
}

size_t writeList(const QStringList &list, char *buf, size_t cap) {
    const QByteArray out = list.join(QLatin1Char('\n')).toUtf8();
    if (buf && cap >= size_t(out.size()))
        std::memcpy(buf, out.constData(), size_t(out.size()));
    return size_t(out.size());
}

} // namespace

extern "C" {
// Installed families that really cover Japanese, UTF-8,
// newline-separated. Qt's writing-system query is loose (fontconfig
// reports Latin-only faces too), so each candidate is checked for
// kana and a common kanji in its own primary face. Writes into `buf`
// when `cap` is large enough and returns the byte length either way
// (size query: buf = null).
size_t bj_japanese_families(char *buf, size_t cap) {
    QStringList covering;
    for (const QString &family : QFontDatabase::families(QFontDatabase::Japanese)) {
        const QFontMetricsF metrics{QFont(family)};
        // あ ア 日
        if (metrics.inFontUcs4(0x3042) && metrics.inFontUcs4(0x30A2) && metrics.inFontUcs4(0x65E5))
            covering.append(family);
    }
    return writeList(covering, buf, cap);
}

// Installed families with a real Latin face (same buffer protocol):
// the writing-system query is loose, so each candidate must carry
// A, a and 0 in its own primary face.
size_t bj_all_families(char *buf, size_t cap) {
    QStringList latin;
    for (const QString &family : QFontDatabase::families(QFontDatabase::Latin)) {
        const QFontMetricsF metrics{QFont(family)};
        if (metrics.inFontUcs4(0x41) && metrics.inFontUcs4(0x61) && metrics.inFontUcs4(0x30))
            latin.append(family);
    }
    return writeList(latin, buf, cap);
}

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
    // The setters only clear Qt's caches; already laid-out Qt Quick
    // text keeps glyphs of the old fonts until the windows hear
    // this (QQuickWindow flushes its glyph caches on it).
    if (auto *app = qobject_cast<QGuiApplication *>(QCoreApplication::instance()))
        emit app->fontDatabaseChanged();
}
} // extern "C"
