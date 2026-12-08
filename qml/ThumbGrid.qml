import QtQuick
import Mosaic.Controls

// Thumbnails four to a row with thin gaps; grouped under lower-case date
// headers ("hoje", "ontem", "dezembro de 2026") when `grouped`.
Flickable {
    id: grid

    property var items: []
    property bool grouped: true
    signal open(int index)

    contentHeight: column.height + 80
    clip: true

    readonly property real gap: 4
    readonly property real cell: (width - Theme.pageMargin * 2 - gap * 3) / 4

    function groupOf(t) {
        const d = new Date(t * 1000), now = new Date()
        const day = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime()
        const diff = Math.round((day(now) - day(d)) / 86400000)
        if (diff === 0) return "hoje"
        if (diff === 1) return "ontem"
        return d.toLocaleDateString(Qt.locale(), "MMMM 'de' yyyy").toLowerCase()
    }

    // [{title, entries: [{item, index}]}]
    readonly property var groups: {
        const out = []
        for (let i = 0; i < items.length; i++) {
            const g = grouped ? groupOf(items[i].time) : ""
            if (!out.length || out[out.length - 1].title !== g) out.push({ title: g, entries: [] })
            out[out.length - 1].entries.push({ item: items[i], index: i })
        }
        return out
    }

    Column {
        id: column
        x: Theme.pageMargin
        width: grid.width - Theme.pageMargin * 2
        spacing: Theme.margin

        Repeater {
            model: grid.groups
            delegate: Column {
                id: group
                required property var modelData
                width: column.width
                spacing: Theme.margin * 0.6
                Label {
                    visible: group.modelData.title.length > 0
                    text: group.modelData.title
                    textStyle: "mediumLarge"
                }
                Grid {
                    columns: 4
                    spacing: grid.gap
                    Repeater {
                        model: group.modelData.entries
                        delegate: Tilt {
                            id: thumb
                            required property var modelData
                            width: grid.cell
                            height: grid.cell
                            onClicked: grid.open(thumb.modelData.index)
                            Rectangle { anchors.fill: parent; color: Theme.chromeLight }
                            Image {
                                anchors.fill: parent
                                source: thumb.modelData.item.thumb
                                fillMode: Image.PreserveAspectCrop
                                asynchronous: true
                                sourceSize: Qt.size(256, 256)
                            }
                            Icon {
                                visible: thumb.modelData.item.video
                                anchors.centerIn: parent
                                name: "play"
                                size: 28
                                color: "#ffffff"
                            }
                            Icon {
                                visible: thumb.modelData.item.favorite
                                anchors { right: parent.right; bottom: parent.bottom; margins: 4 }
                                name: "star"
                                size: 14
                                color: "#ffffff"
                            }
                        }
                    }
                }
            }
        }
    }
}
