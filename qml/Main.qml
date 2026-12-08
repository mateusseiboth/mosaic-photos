import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Photos

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Fotos"

    Gallery { id: gallery }

    PageStack {
        id: stack
        anchors.fill: parent
        Component.onCompleted: push(Qt.resolvedUrl("Hub.qml"), { gallery: gallery })
    }

    MessageBox {
        id: error
        title: "Fotos"
        buttons: ["ok"]
    }
    Connections {
        target: gallery
        function onFailed(message) { error.message = message; error.show() }
    }

    // Development: `--screenshots=<dir>` walks through the main views.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1400
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const hub = stack.get(0)
            const items = JSON.parse(gallery.itemsJson)
            const steps = [
                () => {},
                () => save("collection"),
                () => hub.pivot.goTo(1),
                () => save("albums"),
                () => stack.push(Qt.resolvedUrl("AlbumPage.qml"), { gallery: gallery, album: "Rolo da câmera" }),
                () => save("album"),
                () => { stack.pop(); stack.push(Qt.resolvedUrl("Viewer.qml"), { gallery: gallery, items: items, index: 2 }) },
                () => save("viewer"),
                () => stack.currentItem.openShare(),
                () => save("share"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
