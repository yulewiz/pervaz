# Pervaz

[Türkçe](README.tr.md)

A dark taskbar for Windows 11, written in Rust. A small candle with its head on fire lives on top of it. His name is Fitil.

![The mascots on the bar, a night train behind them](gorsel/kapak.webp)

## What it does

- **Bar:** live window previews, drag to reorder, multiple displays. Keep it full width, let it grow when needed, or have it slide away when a window is maximized. Drop a file on an app's icon to open it with that app.
- **Start:** search, your pins, and saved window layouts. One click puts your windows back where you saved them. It remembers up to four windows per app. Folders, games, minimized and full-screen windows and those running as administrator are left out.
- **Alt+Tab:** live windows together with your browser tabs. Start typing to filter the windows, press a number to jump, press Delete to close. The down arrow takes you into a browser's tabs.
- **Panels:** clock and calendar, sound, Wi-Fi, Bluetooth, screen brightness, battery, notifications. Scroll over an app's icon to change only that app's volume.
- **Claude and Codex limits:** what is left shows on the bar.
- **Messenger:** when the Claude desktop app, or Codex in the ChatGPT desktop app, finishes a job or needs an answer, the mascot runs to its icon and tells you. Each has its own switch.
- **Themes:** seven plain colors and four moving sceneries (Coast, Sakura, Storm, Last Train).
- **Folder windows:** the title bar takes the theme color, with round yellow, green and red buttons.
- **Mascots:** Fitil, Pervane, Tüplü, Pati, Filiz, Pof and Manta. They know which app they are standing on and act accordingly. Turn them off and their motion is never loaded into memory.

It speaks 58 languages and picks the one Windows uses. Regional differences in Spanish, Portuguese, French, English and Chinese are written separately. The translations were made with AI. If something sounds wrong in your language, fix the file in [`diller`](diller) or open an issue.

## Install

### Windows 11

1. Download **Pervaz-Kur.exe** from [Releases](../../releases) and open it. It is about 365 MB, most of it the motion of the seven mascots.
2. The installer is not signed. If SmartScreen warns you, make sure the file came from this repository, then choose **More info > Run anyway**.
3. Click **Install**, then **Open Pervaz**. Later you can find Pervaz in the Start menu.

The mascots need the H.264 decoder in Windows. On Windows 11 N without the Media Feature Pack they stay hidden, and the reason is written to `pervaz.log` next to the program.

The Windows taskbar stays visible at first. To hide it, right-click the Pervaz Start button and turn on **Pervaz settings > System > Hide the Windows taskbar**.

- **To quit**, right-click an empty part of the bar and choose **Quit Pervaz**. The Windows taskbar comes back. If it ever gets stuck, open the **Bring back the Windows taskbar** shortcut in `%LOCALAPPDATA%\Programs\Pervaz`.
- **To update**, open the new installer and click **Install**. Your settings stay.
- **To uninstall**, go to **Settings > Apps > Installed apps > Pervaz > Uninstall**. Tick the box if you want your settings gone too.
- **To run it without installing**, extract all of **Pervaz-Windows.zip** into an empty folder and open `pervaz.exe`. To update, quit Pervaz and extract the new ZIP into the same folder. To remove it, first turn off **Pervaz settings > System > Open at startup**, quit Pervaz and delete the folder.

### Mac (macOS 13 or later)

On the Mac there is only **Fitil**, a menu bar app with the mascots, the Claude and Codex limits and the Claude and Codex messenger. It does not replace the Dock.

1. Download **Fitil-Mac.dmg** from [Releases](../../releases), open it and drag **Fitil** to **Applications**.
2. Open Fitil from Applications. It is not notarized by Apple, so macOS may block it. If you are sure the file came from this repository, close the warning, go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway** next to Fitil.
3. So that the mascot can find the exact position of the Dock icons, click Fitil in the menu bar and click **Allow**.
4. Turn on Fitil in **System Settings > Privacy & Security > Accessibility**. If it is not in the list, add it from Applications with **+**.

**To update**, choose **Quit** in the Fitil menu, drag Fitil from the new DMG to Applications and choose **Replace**. macOS may ask for steps 2 and 4 again.

**To uninstall**, turn off **Open at login** in the Fitil menu, choose **Quit** and move Fitil from Applications to the Trash. To clear its settings as well, run `defaults delete com.pervaz.fitil` in Terminal.

## Privacy

Pervaz has no server, asks for no account and collects nothing.

- **Kept on your computer:** your settings, pins and window layouts, which apps were open last and where (for picking up where you left off), when you last looked at the notifications and the last known Claude limit. On Windows these are text files next to the program, on the Mac they are in the app's preferences.
- **Shown but not kept:** recent files and notifications come from Windows' own lists. Browser tab titles are read only when you use Alt+Tab. None of this is written to disk.
- **Claude and Codex:** the Codex limit and the messages are read from the session records on your computer. For Codex the program looks for the lines that say a job started, finished, stopped or asked something, and does not keep or show what is said in the chat. The name of the session appears in the mascot's bubble.
- **What goes to the internet:** only the Claude limit. It is on by default and asks the installed Claude Code `/usage` now and then.

The limits, the messenger and picking up where you left off can each be turned off in settings.

## Build from source

On Windows you need Rust and the MSVC build tools.

```
cargo build --release
```

The frames of the mascots and sceneries (`*.bin`) are too large for the repository, so they come with the release package. They belong in the same folder as `pervaz.exe`. If a mascot's file is missing, Fitil takes its place. Without the scenery file the moving themes stay plain. The Blender sources of all of them are here, so you can render them again.

The code and its comments are in Turkish.

| Folder | Contents |
|---|---|
| `src` | The program |
| `diller` | Translations, shared by Windows and Mac. `liste.tsv` says where each text appears and how much room it has |
| `fitil`, `maskot` | Blender models and motions of the mascots |
| `sahne` | Blender sources of the sceneries |
| `mac` | Fitil for Mac |
| `kurulum` | The Windows installer and package writer |
| `paket` | Release scripts |

### Making the packages

The packages are made from the frames in the release. Extract the `.bin` files of **Pervaz-Windows.zip** into `target/surum/veri` and run:

```powershell
.\paket\windows.ps1
```

The installer, the ZIP and their SHA-256 file are written to `target/surum`.

For the Mac package, prepare the frames on Windows (needs Python with NumPy), copy `target/surum/mac` to a Mac with the Xcode command line tools and run the script there:

```
python mac/cevir.py target/surum/veri target/surum/mac
bash paket/mac.sh "/path/to/the/frames"
```

### Rendering the frames again

You need Blender 5.3, Python with NumPy and Pillow, Node.js, Git Bash and an FFmpeg with libx264. `fitil/hareket.js` writes the motions, `fitil/uret.sh` and `maskot/tam.sh` render them, `fitil/paket.py` packs them and `maskot/kartlar.sh` makes the portraits for the settings. For the sceneries, `sahne/uret.sh` and `sahne/bulut.py` render and `sahne/paket.py` packs. Each script says at the top what it expects. On one computer this takes a long time.

### Tests

```powershell
$env:PERVAZ_KARELER = (Resolve-Path target/surum/veri).Path
cargo test --release -- --test-threads=1
```

Written together with [Claude](https://github.com/claude) and [Codex](https://github.com/codex). App names and icons in the pictures belong to their owners.

## License

[MIT](LICENSE)
