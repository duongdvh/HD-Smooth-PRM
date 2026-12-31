<div align="right">

[🇻🇳 **TIẾNG VIỆT**](README.md) &nbsp;·&nbsp; [🇬🇧 **ENGLISH**](README.en.md)

</div>

<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth PRM</h1>
<p align="center">A customizable desktop shell for Windows 11 and Windows 10 (preview).</p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth PRM takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **Smooth PRM 1.0.0** is the first independent release. Do not run the original Smooth Pro and Smooth PRM at the same time. Download only an MSI published on the release page.
> [Download the latest x64 MSI](https://github.com/duongdvh/HD-Smooth-PRM/releases/latest) · [Release notes](CHANGELOG.md)

## About Smooth PRM

Smooth PRM is a community modification of [Smooth by fursonek](https://github.com/fursonek/smooth). It keeps the original project’s native Windows shell approach and extends it with additional Taskbar layout, Home, appearance, widget, tray, browser-profile, folder, preset, context-rule and MSI installation controls.

**Maintainer:** [duongdvh](https://github.com/duongdvh)

**Upstream development:** [100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro)
**TikTok:** [@100dayvibecoding](https://www.tiktok.com/@100dayvibecoding)
**Upstream source:** [github.com/fursonek/smooth](https://github.com/fursonek/smooth)
**Modified project:** Smooth PRM, released under the applicable terms of the upstream GPL-3.0 project.


## Notable project updates

See [PROJECT_UPDATES.md](PROJECT_UPDATES.md) for key changes, user impact, verification and important notes. Versioned release history remains in [CHANGELOG.md](CHANGELOG.md).

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, GPU, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, with the system tray on the right. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Enable *Settings → Widgets → GPU* to show load, graphics memory or temperature on the bar or in Resources.
Choose a graphics card or follow the busiest one. If the driver has no temperature reading, the bar shows load.

To keep maximised windows clear of Smooth PRM, enable *General → Replace the taskbar*, set
*Taskbar → Hide by itself* to *Never* and turn on *Keep space for the bar*.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program; drop 1–20 images to get optional offline image tools (see below);
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**Receive with VietQR.** Right-click the pill and choose **Receive with VietQR**. Enter a bank short name, code (e.g. `VCB`) or BIN from the offline list and check the bank shown. Enter the account number (up to 19 digits, including any leading zeros). Optionally enter a positive whole VND amount of up to 13 digits and an unaccented note of up to 25 printable ASCII characters.

Select **Create VietQR** for the sender to scan. Leave the amount blank to let the sender enter it. The app generates the code offline and cannot verify ownership or confirm payment. Check the recipient and amount in the banking app before sending money.

Turn off *Settings → Notifications → Home popups* to keep Home steady when changing volume, receiving
notifications or login codes, or taking screenshots. You can still open Home and adjust the volume.

**Presentation mode** is available from the pill's right-click menu or *Settings → General*. It turns on the existing privacy protections immediately, counts down three seconds, and shows the latest eligible Ctrl/Alt/Win shortcut on the pill for two seconds. Click the pill to stop. No key history is saved or sent, and it does not record video. Ordinary typing, Shift-only, right Alt (AltGr), repeats, injected keys and layout-dependent punctuation are excluded. Shortcut display is off at startup even if the privacy preference was saved. It pauses in Game mode and does not capture in `--try`.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.
Select a link to show its QR code or a picture to extract text using Windows OCR. Set the history size and automatic expiry of unpinned items in *Settings → Privacy*.

**Text tools** run locally. In <kbd>Win</kbd>+<kbd>V</kbd>, right-click a text item or select **Aa** in its preview.
Choose a command to correct Vietnamese Telex (`tieengs Vieetj` → `tiếng Việt`), remove Vietnamese accents, or change to uppercase or lowercase.
Paste the copy with <kbd>Ctrl</kbd>+<kbd>V</kbd>. The original and its pin stay in history. The tools skip URLs, email addresses and recognised code.
If the text is unchanged, the clipboard stays as it was.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Work contexts.** Open Start and choose the Workspaces icon at the bottom, or type `Workspaces`. Choose Save workspace and enter a name, for example `save workspace Study`. In Vietnamese use `lưu bối cảnh Học tập`, in Polish `zapisz przestrzeń Nauka`. Type the saved name to restore, or choose **Open with Focus** to start the configured Focus duration (an existing timer is kept). Saving an existing name is explicitly labelled Replace workspace; Delete workspace removes the saved layout only.
Smooth reuses matching windows, launches missing apps, and restores their relative work-area positions on each display; if a display is unavailable it uses the primary display. It never closes other windows. Elevated, fullscreen, hung, unavailable or noncompliant windows are reported as skipped. Up to 24 contexts with 64 windows each are supported. Window titles (for matching), app identity and placement are stored locally through DPAPI; document contents, browser tabs and sessions are not restored. Single-instance apps may not open enough separate windows.

**Alt+Tab** shows live windows. Type to filter or press a number to jump. Hover over a window and click **×**
to close it, or press <kbd>Delete</kbd> to close the selected window.

**AI plan limits** show remaining or used percentages and reset times for Codex, Claude Code, Antigravity,
[T3 Code](https://github.com/pingdotgg/t3code) and [custom sources](#limits-from-anywhere). Click the AI tile or the AI
card in Resources to see each limit. In *Settings → AI limits*, preview Bars, Rings, Tiles and Compact. Choose Rings,
Logos, Logo + % or Name + % for the Taskbar independently. Circular or square avatars and seven OpenAI colours carry
through to the Taskbar, Resources and the panel.

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker and night light. Click the network, volume or battery icon to open it. Right-click an icon for its
own menu. Scroll over the status area to change the volume or middle-click the speaker to toggle mute.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There are dark and light themes, English, Polish and Vietnamese, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus background apps. Use arrows to choose an icon, <kbd>Enter</kbd> to activate it, <kbd>Shift</kbd>+<kbd>F10</kbd> for its menu and <kbd>Esc</kbd> to close |
| <kbd>Win</kbd>+<kbd>N</kbd> | calendar, agenda and notifications |
| <kbd>Win</kbd>+<kbd>X</kbd> | Windows tools and power options, also available by right-clicking Start |
| <kbd>Win</kbd>+<kbd>Space</kbd> | switch keyboard layouts in Windows |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Taskbar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

**Arrange the taskbar.** Right-click CPU or Disk and choose *Taskbar layout*, or search for `taskbar` in Start.
Align the row to the left, centre or right.
*Whole row* centres everything together. *Start + apps* centres the app buttons when space permits.
If one side runs out of room, use *Balance sides* to move the app group between tiles while keeping the other tiles in order.
Choose *Right edge* to keep the system tray and clock on the right.

Drag a tile on the bar, or use *Move left* and *Move right* in its menu. In *Settings → Taskbar*, drag a row, select
a row and then its destination, or use the arrows. Press <kbd>Esc</kbd> to cancel. The same page lets you lock dragging
on the bar, adjust spacing, switch to compact readings and bring back hidden widgets.

**Virtual desktops.** Enable *Settings → Widgets → Virtual desktops → Show on the bar* (off by default).
The number shows the current desktop and total count. Click the left/right arrows or scroll on the tile to switch one desktop at a time without wrapping. Click the number to open the controls, including when the tile is folded or in the overflow menu.
Win+Tab remains Windows' Task View. If Explorer does not expose the desktop information, the tile shows a dash and switching is unavailable.

To use Vietnamese, select *Settings → General → Language → Tiếng Việt*.

Turn on *Settings → Taskbar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Taskbar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

**System tray.** Click the arrow to see hidden icons. Drag icons between this panel and the bar to pin or unpin them.
Drag within either area to change their order. On narrow monitors extra pins move into the panel until there is room again.
*Settings → System tray* controls the position, grid size, status buttons, privacy indicators and clock.
The language indicator follows the focused window. Select it to pick a keyboard layout. During initial setup Smooth
pins a running EVKey or UniKey switch if the tray has no pins yet.

Click the clock or bell to see the month, agenda and notifications. The moon button quiets Smooth alerts.

The calendar in Home and Win+N also displays Vietnamese lunar dates (UTC+7, offline, Gregorian dates 1901–2100). An asterisk marks a leap month; select a date for the full lunar date.
Select a day, optionally type a title in the add-event field, then choose **Add lunar reminder (title above)** and select an annual anniversary, monthly lunar day 1 or monthly full moon (day 15). Monthly reminders include leap months, and the calendar selects the first occurrence on or after the chosen day. Annual reminders require the exact lunar day, month and leap status; years without that date are skipped. Deleting an occurrence deletes the series.
The pill reminds once per due Vietnamese day from 08:00, while Smooth is running with notification popups enabled. Focus, Do not disturb and Presentation mode defer reminders; missed days are not replayed. Reminders are kept locally with personal events.
Right-click the clock for the Windows notification centre. Select the far right corner to show or restore the desktop.

### Image tools on the pill

Drop 1–20 image files on the pill and choose **Compress to JPEG (75%)**, resize the long side to **1280/1920 px (PNG)**, or **Merge images into PDF** (one A4 page per image, in drop order). Choose **Keep in stash** to skip processing; the original group is always stashed as before. Right-click an image-file group in Win+V to reopen Image tools. Mixed or non-image groups keep the existing stash behavior.

Results go in a fresh `Smooth output` (or numbered) folder beside the first source and appear in the stash. Sources and previous results are never overwritten. Processing uses the installed Windows WIC codecs offline (HEIC/AVIF require the corresponding codec); limits are 40 megapixels and 128 MiB per source. Compression skips a result that is not smaller, PNG resize keeps transparency and never upscales; JPEG/PDF composite transparency on white. Only the first frame is used and metadata is not copied. PDF caps each image at 2400 px on the long side and fails as a whole if any image fails.

### Lyrics (LRCLIB)

Off by default. Enable **Settings → Home → Lyrics** to send the song title and artist to `lrclib.net`. When timed lyrics are available, the activity pill shows the current line; the Home Lyrics tab lets you scroll or page through all lines. Plain lyrics are shown in Home only. Presentation mode hides lyrics and stops future requests (an already-started request may finish but its result is discarded). Lyrics are held in memory only. Based on [Smooth v0.7.1 by fursonek](https://github.com/fursonek/smooth/tree/v0.7.1), GPL-3.0.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Run `winver` to check your build. The `Smooth-PRM-<version>-x64.msi` installer supports Windows 11 x64 and, Windows 10 x64 build 18363 or newer in preview. It installs for the current user in
`%LOCALAPPDATA%\Programs\Smooth PRM`. Open **Smooth PRM** from Start. The MSI is not Authenticode-signed; updates use a separate detached signature. Windows may show
a warning on first use.

Enable *Settings → General → Start with Windows* to launch Smooth PRM when you sign in.

To build the installer locally, use [Rust](https://rustup.rs) with the x64 MSVC toolchain, the Visual Studio C++ build
tools and the .NET 10 SDK. In PowerShell at the repository root run

```powershell
.\build-msi.ps1
```

The script restores the WiX SDK, builds the release binary, checks its version and writes the MSI to `out\`.
To try the installed program beside the Windows taskbar, run the following in PowerShell.

```powershell
& "$env:LOCALAPPDATA\Programs\Smooth PRM\smooth.exe" --try
```

On Windows 10, try this before starting Smooth PRM normally. The Taskbar uses Segoe UI and Segoe MDL2 Assets when newer fonts are missing. If Windows cannot enable Live glass on a display, Smooth PRM uses Wallpaper on that display. With Windows transparency turned off, it uses Solid unless you enable the wallpaper fallback in Appearance.

Under *Settings → Updates*, choose **Check now** and **See what is new**. **Update now** downloads the MSI, checks its size,
SHA-256 and detached signature and installs it. Closing the panel while it downloads defers installation. With optional background
downloads enabled, choose **Install now** when ready. Smooth PRM saves a settings backup in `backups\config-before-update.toml`,
restores the Windows taskbar, and reopens after Windows Installer finishes. Restart Windows if the installer requests it.

For a manual upgrade, quit Smooth PRM and run the newer MSI. The updater uses the accompanying `.msi.sig` file automatically.
Use *Settings → Apps → Installed apps → Smooth PRM* to remove it. Settings, to-dos and events live in
`%LOCALAPPDATA%\Smooth PRM` and survive upgrades and removal.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 3.6 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. Smooth PRM checks GitHub for stable releases after startup and every six hours by default.
Turn off automatic checks under *Settings → Updates*. GitHub receives your network address and the app name and version.
Other network features depend on what you enable.

| | |
|---|---|
| New versions | A public request for the latest release and, when downloading, its assets on [GitHub](https://github.com/duongdvh/HD-Smooth-PRM/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the HTTPS calendar addresses you add. Local `.ics` files are read on the PC |
| AI plan limits | the `https://` addresses you add, plus Google quota checks through `agy` if you enable Antigravity |

Creating a VietQR code saves only the latest bank BIN and account number in `vietqr.dat`, encrypted with Windows DPAPI for the current user. Closing the panel clears the amount and note. Choose **Forget account** to delete the saved details. Presentation mode hides the command and closes an open VietQR panel. Anyone who sees the QR code can read the transfer details.

Login codes are found in local notifications. Clipboard history can be switched off and skips items marked private by password managers.
Smooth PRM uses Windows DPAPI for the current Windows account to encrypt the history list and new clipboard pictures on disk.
Existing history is migrated automatically. Older PNGs stay readable. Opening, editing, revealing or dragging a picture as a file
leaves a regular PNG on disk so other apps can keep using it.

Smooth PRM reads T3 Code and Codex limits from local files. After you connect Claude Code, it reads the status line
and checks for a recent local `/usage` report for the signed-in account. For optional Antigravity checks, the CLI
handles sign-in and Smooth PRM keeps the latest quota reading in memory.
The pictures of people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

For **Claude Code**, choose *Settings → AI limits → Claude Code → Connect*. The status line can supply the five-hour
and seven-day limits after your first response. To check sooner, run `/usage` inside Claude Code in a terminal, then
choose *Refresh* in Smooth PRM. This rereads local data. Claude Code needs to report percentages for your plan.
If Smooth PRM moved, choose *Reconnect* to update the command. An existing custom status line still receives its
original input. [Claude Code status line](https://code.claude.com/docs/en/statusline)

For **Antigravity**, sign in to the Antigravity CLI (`agy` 1.4.8 or later) and enable *Settings → AI limits → Antigravity*.
This starts off disabled. The panel shows each window with a percentage or both a remaining count and a total in the
[CLI usage report](https://antigravity.google/docs/cli/commands/usage/). When several groups are available, choose
*Automatic*, *Gemini* or *Claude & GPT* under *Antigravity on Taskbar*. Automatic shows the tightest limit for the
selected period. Use the refresh button for an immediate check. You can also add a UTF-8 JSON usage report as a file
under *Other sources*.

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.
OpenAI, Claude and Antigravity icons by [LobeHub](https://github.com/lobehub/lobe-icons), used under the
[MIT licence](crates/shell/res/LobeIcons.LICENSE.txt).

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
