import QtQuick
import Mosaic.Controls

// One album: small-caps "FOTOS", the album name as header, its grid.
Page {
    id: page
    property var gallery
    property string album

    readonly property var items: gallery ? JSON.parse(gallery.itemsJson).filter(m => m.album === album) : []

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin * 2; text: "Fotos"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        width: page.width - Theme.pageMargin
        text: page.album.toLowerCase()
        textStyle: "huge"
        wrapMode: Text.NoWrap
        elide: Text.ElideRight
    }
    ThumbGrid {
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        items: page.items
        onOpen: (i) => {
            const m = page.items[i]
            if (m.video) page.gallery.openVideo(m.path)
            else page.stack.push(Qt.resolvedUrl("Viewer.qml"), { gallery: page.gallery, items: page.items, index: i })
        }
    }
}
