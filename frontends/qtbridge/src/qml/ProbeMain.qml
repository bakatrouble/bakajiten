// Test-only wrapper for the offscreen probe harness
// (tests/qml_probe.rs): the real Main window plus ProbeDriver.
// Production loads Main.qml directly; this file exists so no
// probe/test code lives in Main. The Rust test hands its
// recorder QObject in as the "probe" initial object on this
// root; ProbeDriver drives the scene and records observations.
import QtQuick

Main {
    id: mainWin

    property var probe: null

    ProbeDriver {
        probe: mainWin.probe
        target: mainWin
        kanjiDialog: mainWin.kanjiDialog
        dictsDialog: mainWin.dictsDialog
        settingsDialog: mainWin.settingsDialog
        aboutDialog: mainWin.aboutDialog
        aboutQtDialog: mainWin.aboutQtDialog
        hoverCard: mainWin.hoverCard
        fileMenu: mainWin.fileMenu
    }
}
