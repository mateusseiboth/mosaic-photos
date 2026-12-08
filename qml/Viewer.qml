import QtQuick
import Mosaic.Controls

// Full-screen photo: swipe between photos, pinch or double-tap to zoom;
// a tap shows or hides the AppBar (favorito, excluir, girar).
Page {
    id: viewer
    property var gallery
    property var items: []
    property int index: 0
    property bool chrome: true

    readonly property var current: items[list.currentIndex] || null

    Rectangle { anchors.fill: parent; color: "black" }

    ListView {
        id: list
        anchors.fill: parent
        orientation: ListView.Horizontal
        snapMode: ListView.SnapOneItem
        highlightRangeMode: ListView.StrictlyEnforceRange
        boundsBehavior: Flickable.StopAtBounds
        interactive: !zoomed
        property bool zoomed: false
        model: viewer.items
        currentIndex: viewer.index
        Component.onCompleted: positionViewAtIndex(viewer.index, ListView.Beginning)
        cacheBuffer: width * 2

        delegate: Flickable {
            id: frame
            required property var modelData
            required property int index
            width: list.width
            height: list.height
            contentWidth: Math.max(width, photo.width * photo.scale)
            contentHeight: Math.max(height, photo.height * photo.scale)
            clip: true
            interactive: photo.scale > 1
            onInteractiveChanged: list.zoomed = interactive

            Image {
                id: photo
                width: frame.width
                height: frame.height
                anchors.centerIn: parent
                source: frame.modelData.video ? frame.modelData.thumb : "file://" + frame.modelData.path
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                autoTransform: true
                sourceSize: Qt.size(2048, 2048)
                scale: 1
                Behavior on scale { NumberAnimation { duration: Theme.durationFast } }
            }
            Icon {
                visible: frame.modelData.video
                anchors.centerIn: parent
                name: "play"
                size: 64
                color: "#ffffff"
            }
            PinchHandler {
                target: photo
                minimumScale: 1
                maximumScale: 6
                minimumRotation: 0
                maximumRotation: 0
            }
            TapHandler {
                onTapped: {
                    if (frame.modelData.video) viewer.gallery.openVideo(frame.modelData.path)
                    else viewer.chrome = !viewer.chrome
                }
                onDoubleTapped: photo.scale = photo.scale > 1 ? 1 : 2.5
            }
        }
    }

    Text {
        visible: viewer.chrome && viewer.current
        x: Theme.pageMargin
        y: Theme.margin * 2
        text: viewer.current ? new Date(viewer.current.time * 1000).toLocaleDateString(Qt.locale(), "d 'de' MMMM 'de' yyyy") : ""
        // Sobre a foto: branco nos dois temas.
        color: "#ffffff"
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
        style: Text.Raised
        styleColor: "black"
    }

    AppBar {
        visible: viewer.chrome
        // Translúcida e escura sobre a foto nos dois temas, como no telefone;
        // os ícones ficam brancos (a AppBar escolhe pela cor).
        color: "#cc000000"
        buttons: [
            AppBarButton {
                icon: "share"; text: "compartilhar"
                enabled: !!viewer.current && shareSheet.targets.length > 0
                onClicked: shareSheet.open = true
            },
            AppBarButton {
                icon: "star"
                text: viewer.current && viewer.current.favorite ? "desfavoritar" : "favorito"
                onClicked: if (viewer.current) viewer.gallery.toggleFavorite(viewer.current.path)
            },
            AppBarButton { icon: "delete"; text: "excluir"; onClicked: confirm.show() },
            AppBarButton {
                icon: "arrow_rotate_clockwise"; text: "girar"
                enabled: viewer.current && !viewer.current.video
                onClicked: viewer.gallery.rotate(viewer.current.path)
            }
        ]
    }

    function openShare() { shareSheet.open = true }

    // "compartilhar": the ways installed (Email, Bluetooth), full screen in
    // the phone's list style.
    Rectangle {
        id: shareSheet
        property bool open: false
        readonly property var targets: viewer.gallery ? JSON.parse(viewer.gallery.shareTargets()) : []
        anchors.fill: parent
        z: 50
        color: Theme.background
        visible: open
        MouseArea { anchors.fill: parent }
        focus: open
        onOpenChanged: if (open) forceActiveFocus()
        Keys.onBackPressed: (e) => { shareSheet.open = false; e.accepted = true }

        Column {
            x: Theme.pageMargin
            y: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin
            Label { text: "COMPARTILHAR"; textStyle: "title" }
            Repeater {
                model: shareSheet.targets
                delegate: Tilt {
                    id: target
                    required property var modelData
                    width: parent.width
                    height: 56
                    Accessible.name: modelData.name
                    onClicked: {
                        shareSheet.open = false
                        if (viewer.current && !viewer.gallery.share(modelData.id, viewer.current.path))
                            shareFailed.show()
                    }
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: target.modelData.name.toLowerCase()
                        textStyle: "extraLarge"
                    }
                }
            }
        }
    }
    MessageBox {
        id: shareFailed
        title: "Não foi possível compartilhar"
        message: "Tente novamente."
    }

    MessageBox {
        id: confirm
        title: "Excluir foto?"
        message: "A foto vai para a lixeira."
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => {
            if (i !== 0 || !viewer.current) return
            const p = viewer.current.path
            const at = list.currentIndex
            viewer.items = viewer.items.filter(m => m.path !== p)
            viewer.gallery.remove(p)
            if (viewer.items.length === 0) viewer.stack.back()
            else list.currentIndex = Math.min(at, viewer.items.length - 1)
        }
    }

    // Keep the favourite star in sync with the library.
    Connections {
        target: viewer.gallery
        function onItemsJsonChanged() {
            const all = JSON.parse(viewer.gallery.itemsJson)
            viewer.items = viewer.items.map(m => all.find(x => x.path === m.path) || m)
        }
    }
}
