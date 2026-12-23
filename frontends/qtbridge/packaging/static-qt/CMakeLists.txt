cmake_minimum_required(VERSION 3.21)
project(stub CXX)
set(CMAKE_CXX_STANDARD 17)
find_package(Qt6 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2 Network DBus OpenGL WaylandClient)
qt_standard_project_setup()
qt_add_executable(stub imports.cpp stubmain.cpp)
target_link_libraries(stub PRIVATE
  Qt6::Quick Qt6::QuickControls2 Qt6::Gui Qt6::Qml Qt6::DBus Qt6::WaylandClient
  Qt6::qtquick2plugin Qt6::qquicklayoutsplugin Qt6::effectsplugin
  Qt6::qtquickcontrols2plugin Qt6::qtquickcontrols2implplugin
  Qt6::qtquickcontrols2basicstyleplugin Qt6::qtquickcontrols2basicstyleimplplugin
  Qt6::qtquicktemplates2plugin Qt6::modelsplugin Qt6::labsmodelsplugin Qt6::qmlplugin
  Qt6::qtqmlcoreplugin Qt6::workerscriptplugin)
qt_import_plugins(stub NO_DEFAULT INCLUDE
  Qt6::QXcbIntegrationPlugin Qt6::QXcbGlxIntegrationPlugin Qt6::QXcbEglIntegrationPlugin
  Qt6::QWaylandIntegrationPlugin Qt6::QWaylandXdgShellIntegrationPlugin
  Qt6::QWaylandEglClientBufferPlugin Qt6::QWaylandBradientDecorationPlugin)
