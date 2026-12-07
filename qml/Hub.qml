import QtQuick
import Mosaic.Controls

// Photos hub: "FOTOS" with the pivots coleção, álbuns and favoritos.
Page {
    id: hub
    property var gallery
    property alias pivot: pivot

    readonly property var items: gallery ? JSON.parse(gallery.itemsJson) : []
    readonly property var albums: gallery ? JSON.parse(gallery.albumsJson) : []
    readonly property var favorites: items.filter(m => m.favorite)

    function view(list, i) {
        const m = list[i]
        if (m.video) gallery.openVideo(m.path)
        else hub.stack.push(Qt.resolvedUrl("Viewer.qml"), { gallery: gallery, items: list, index: i })
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Pivot {
        id: pivot
        anchors.fill: parent
        anchors.topMargin: Theme.margin
        title: "Fotos"

        PivotItem {
            header: "coleção"
            ThumbGrid {
                anchors.fill: parent
                items: hub.items
                onOpen: (i) => hub.view(hub.items, i)
            }
            Label {
                visible: hub.items.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Nenhuma foto ainda. As fotos que você tirar ou salvar em Imagens aparecem aqui."
                textStyle: "subtle"
            }
        }

        PivotItem {
            header: "álbuns"
            GridView {
                id: albumGrid
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                clip: true
                cellWidth: (width - Theme.pageMargin) / 2
                cellHeight: cellWidth + 52
                model: hub.albums
                delegate: Tilt {
                    id: album
                    required property var modelData
                    width: albumGrid.cellWidth - Theme.margin
                    height: albumGrid.cellHeight - Theme.margin
                    onClicked: hub.stack.push(Qt.resolvedUrl("AlbumPage.qml"), { gallery: hub.gallery, album: album.modelData.name })
                    Rectangle {
                        id: cover
                        width: parent.width
                        height: width
                        color: Theme.accent
                        Image {
                            anchors.fill: parent
                            source: album.modelData.cover
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            sourceSize: Qt.size(320, 320)
                        }
                    }
                    Text {
                        anchors.top: cover.bottom
                        anchors.topMargin: 4
                        width: parent.width
                        elide: Text.ElideRight
                        text: album.modelData.name
                        color: Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontNormal
                    }
                    Text {
                        anchors.bottom: parent.bottom
                        text: album.modelData.count
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontSmall
                    }
                }
            }
        }

        PivotItem {
            header: "favoritos"
            ThumbGrid {
                anchors.fill: parent
                grouped: false
                items: hub.favorites
                onOpen: (i) => hub.view(hub.favorites, i)
            }
            Label {
                visible: hub.favorites.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Toque na estrela ao ver uma foto para guardá-la aqui."
                textStyle: "subtle"
            }
        }
    }
}
