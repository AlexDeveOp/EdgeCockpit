# Install and set up EdgeCockpit

**English** | [Español](INSTALL.es.md)

Choose what you want on the Xeneon Edge. You can have both.

| | Keys | Dials and touch strip | Shown by |
|---|---|---|---|
| **8x4 profile** | 32 | No | The Stream Deck widget of iCUE |
| **Panel** | 36 | 6 | The EdgeCockpit widget |

## 1. Before you start

- Windows 10 or later, and Star Citizen.
- The [Stream Deck app](https://www.elgato.com/downloads) 7.1 or later. You don't need a Stream Deck, but
  the app has to stay open: it runs the plugin.
- [Corsair iCUE](https://www.corsair.com/icue) 5.54 or later.

## 2. Turn on the telemetry in the game

In Star Citizen, open **Options > Comms, FOIP, VR & Head Tracking** and turn on the game telemetry and
its actions. Or close the game and add these lines to `user.cfg`, in the folder of the version that you
play (for example `StarCitizen\LIVE`); create the file if it isn't there:

```
server.game.telemetry.enabled = 1
server.game.telemetry.trigger.actions.enabled = 1
```

Without the second line the keys show data but can't send actions.

## 3. Install the plugin

1. Download `EdgeCockpit.streamDeckPlugin` from
   [Releases](https://github.com/AlexDeveOp/EdgeCockpit/releases), or
   [build it](../README.md#build).
2. Optional: [verify the download](../SECURITY.md#verify-a-download).
3. Open the file and accept the installation in the Stream Deck app.

It installs next to the official StarDeck plugin.

## 4a. The 8x4 profile

1. In iCUE, put the **Stream Deck** widget on the Xeneon Edge at size **L** or **XL**.
2. In the Stream Deck app, choose that device at the top, and drag any EdgeCockpit key onto it.
3. Select the key, open **Global Plugin Settings > Profiles** and press **Install** beside
   *EdgeCockpit profiles*. Accept the profile in the app.

If the official StarDeck plugin also changes the pages of that device, turn off its automatic switching
for it, so that the two don't compete.

## 4b. The panel

1. Download `EdgeCockpit.icuewidget` from Releases.
2. In iCUE, open the widgets of the Xeneon Edge, press the **+** above the list and choose the file.
3. Place it at size **L** or **XL**. If iCUE asks, allow the connection to `localhost`.

It takes a few seconds to start the first time.

### Looks

Select the widget in iCUE to change:

- **Layout:** dial screens beside or below the keys, and **Move by touch**: drag a key or a screen onto
  another to swap them. Turn it off to play.
- **Widget background:** color, picture or video. With opacity 0 you see the wallpaper of the Xeneon.
- **Keys and dials:** colors, opacity and borders.

### Editor

![The editor: the panel on the left and the settings of the chosen dial on the right](images/editor.png)

On the same PC, open <http://localhost:2950/?edit> in a browser.

- Click a key or a dial to choose its action and settings. Drag one onto another to swap them.
- **Export** saves your layout to a file, and **Import** loads one. Layouts made with the actions of the
  official plugin work too.
- **Restore the default** goes back to the first layout. Importing and restoring keep a copy of the
  current one in `%APPDATA%\EdgeCockpit`.
- The last list changes the language: Automatic, Spanish or English. Key labels and the settings of each
  action are in English.

### Dials

Slide on the strip to turn the dial, tap it for a touch, and hold it for a long touch. The buttons turn
(`‹` `›`) and press (`●`) the dial.

## If something doesn't work

| You see | What to do |
|---|---|
| **OFFLINE** on the keys | The game isn't running or its telemetry is off: see step 2, in the folder of the version that you play. |
| **STALE** | The game isn't sending data: menus and loading screens do this. |
| Data, but the keys do nothing in the game | Turn on the telemetry actions (step 2). Many actions only work in the right seat or mode. |
| The connection is refused | Enter the telemetry passphrase from the game's options under **Global Plugin Settings**. The panel and your Stream Deck each have their own. |
| DEBUG OFF on the Game key | It needs the line `server.game.telemetry.debug.displayinfo = 1` in `user.cfg`. |
| The widget says to open the Stream Deck app | Open it and check that EdgeCockpit is installed. Another program may be using port 2950; the panel starts up to 15 seconds after the port is free. |
| Stream Deck asks to install a profile each time you enter or leave a ship | The official StarDeck plugin asks, if you declined its profile. On one of its keys, open **Global Plugin Settings > Profiles** and untick that device, or turn **Auto switch** off. |
| The widget only offers size S or M | Another widget takes the space beside it: move or remove it. |

Still stuck? [Open an issue](https://github.com/AlexDeveOp/EdgeCockpit/issues/new/choose), without your
passphrase or other private data.

## Update or uninstall

- **Update:** open the new `.streamDeckPlugin`, and import the new widget if there is one. Your layout stays.
- **Uninstall:** remove the plugin in the Stream Deck app and the widget in iCUE. Delete
  `%APPDATA%\EdgeCockpit` to remove the panel's layout too.
