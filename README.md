<div align="center">

<img src="docs/anh/cover.png" alt="BlitzBlitz, a lightweight self-tracker for Windows and Android" width="100%">

<br><br>

[![Latest release](https://img.shields.io/github/v/release/RealDangTan/BlitzBlitz?style=for-the-badge&label=latest&labelColor=23284a&color=ffd21f)](https://github.com/RealDangTan/BlitzBlitz/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/RealDangTan/BlitzBlitz/build.yml?branch=main&style=for-the-badge&label=build&labelColor=23284a)](https://github.com/RealDangTan/BlitzBlitz/actions/workflows/build.yml)
[![Your data: local](https://img.shields.io/badge/your%20data-local-4cc3ff?style=for-the-badge&labelColor=23284a)](#everything-stays-on-your-device)
[![Made with Rust](https://img.shields.io/badge/made%20with-Rust-ff8a65?style=for-the-badge&labelColor=23284a)](#under-the-hood)
[![Price: free](https://img.shields.io/badge/price-free-c794ff?style=for-the-badge&labelColor=23284a)](#download)

**[Download](#download)** · **[Why](#why-it-exists)** · **[Tasks](#tasks)** · **[Habit](#habit)** · **[Board](#board)** · **[Profile](#profile)** · **[Privacy](#everything-stays-on-your-device)** · **[Desktop widgets](#on-your-desktop)** · **[Phone](#on-your-phone)** · **[Under the hood](#under-the-hood)** · **[Support](#support-the-project)**

</div>

BlitzBlitz is a lightweight self-tracker for Windows and Android. It keeps what you have to do, what you do every day, what you're thinking about, and what you've already finished, all in one small app. The installer is 11 MB. There is no account, and everything is stored on your own device.

**Get it for [Windows](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz-cai-dat.exe) or [Android](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz.apk).** It's free.

| | Part | What it holds |
|:-:|---|---|
| 🟦 | **[Tasks](#tasks)** | What needs doing, and when |
| 🟧 | **[Habit](#habit)** | What you keep showing up for |
| 🟩 | **[Board](#board)** | Ideas, before they turn into work |
| 🟪 | **[Profile](#profile)** | What you've finished, ready for your CV |

## Why it exists

If you've used TickTick or Atoms, Tasks and Habit will feel familiar. BlitzBlitz takes what those apps do well and puts it under one roof. Board and Profile are there for two problems those apps leave alone.

**Ideas disappear.** With AI writing half the code, anyone can start a new project every weekend, and plenty of people do. The ideas show up in the shower, on the bus, at 1 a.m., and most end up in a chat with yourself that you never reopen. Board is a field notebook for them. Scribble it down fast, then turn the note into a real task while you still feel like doing it.

**Finished work disappears too.** People ship more than ever and track almost none of it. Then somebody asks for a CV, or you wonder where the year went, and nothing comes to mind. Profile collects it as you go. When you finish something big, it asks you for one sentence and keeps the answer.

<div align="center">
<img src="docs/anh/note-to-task.webp" alt="A sticky note on a Board becomes a task with one click, then shows up in the Tasks inbox" width="100%">
<br>
<sub>An idea on a Board becomes a task in your Inbox. One click, nothing to retype.</sub>
<br><br>
</div>

## Everything stays on your device

This is the rule the rest of the app is built around. Your data lives in one SQLite file and one photo folder on your own machine. There is no BlitzBlitz account and no BlitzBlitz cloud, and nobody is collecting usage data.

If you want your PC and phone to match, you set up the sync server yourself, on your own free Cloudflare plan. Everything is encrypted before it leaves the device, so even your own server only holds locked packets.

| Your data | Normally | If you turn on your own sync |
|---|---|---|
| Tasks, habits, notes, results | On this device | Encrypted, then sent to your server |
| Boards | On this device | Only the boards you pick |
| Projects and the blocks on your Profile page | On this device | Still never sent |
| Your original files | Read where they are, never moved or edited | Still never sent |

The app goes online for four things, and you start each of them: your own sync server, the AI and tools you choose to connect, a one-time download of the voice pack, and new words for the Flashcard widget once you pick a language. Skip all four and it works the same with the network off.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/devices.webp" alt="Devices and backup settings: this PC, a phone, a tablet, and daily backup">
<h4>Your devices, your backup</h4>
Your PC backs itself up every day. To add a phone, scan a QR code. That code is the key, and no email or password is involved.
</td>
<td width="50%" valign="top">
<img src="docs/anh/add-project.webp" alt="Adding a project folder: the app says your files stay where they are">
<h4>Files stay put</h4>
Point Profile at a project folder and it reads the files right there. Nothing is copied, moved or changed.
</td>
</tr>
</table>

Setting up sync takes one sitting and no credit card. The app walks you through it: open Settings, go to Devices and backup, and press Add device. If you only use one device, you never need it.

## Tasks

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/anh/tasks-dark.webp">
  <img src="docs/anh/tasks.webp" alt="Tasks in Kanban view, with tasks, a sticky note and countdown cards side by side" width="100%">
</picture>

Type a line, press Enter, done. Add a date, a reminder, a repeat, a deadline, tags, sub-tasks or photos only when the task needs them.

- **Four ways to look at the same list:** List, Kanban, Priority Matrix and Calendar.
- **Sticky notes and countdowns** sit next to your tasks. There are 29 countdown card styles, and they understand the lunar calendar too.
- **Reminders that reach you.** On PC, a small card pops up on the desktop. On Android, the notification has Done, 10 minutes and 1 hour buttons that work even when the app is closed.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/task-detail.webp" alt="A task open in the side panel with notes, a wireframe, sub-tasks, a linked board and a PDF">
<h4>Everything about a task in one place</h4>
Notes in Markdown, photos, files, sub-tasks, and a link back to the board where the idea came from.
</td>
<td width="50%" valign="top">
<img src="docs/anh/matrix.webp" alt="Priority Matrix with every task as a colored dot">
<h4>Priority Matrix</h4>
Each task is a dot. Higher means more important, further right means more effort. Drag a dot to change both.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/day.webp" alt="Day calendar with tasks placed by the hour and a list of tasks without a date">
<h4>Plan the day by the hour</h4>
Drag undated tasks from the side list onto the hour you'll do them.
</td>
<td width="50%" valign="top">
<img src="docs/anh/year.webp" alt="Year calendar with darker squares on busier days">
<h4>See the whole year</h4>
Darker squares are busier days. This is what 754 tasks look like.
</td>
</tr>
</table>

## Habit

<div align="center">
<img src="docs/anh/habit.webp" alt="Holding a habit bubble until its ring fills up, then a dotted line lights the way to the next habit" width="100%">
<br>
<sub>Hold a bubble to log today. Linked habits light up the path to the next one.</sub>
<br><br>
</div>

Your habits are bubbles on a canvas, and the more days you put in, the bigger they grow. Group them, link them into a chain, and leave photos and notes next to them, like a corner of your wall.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/habit-new.webp" alt="Creating a habit by completing the sentence: I will sketch, when, so I become someone who">
<h4>One sentence to start</h4>
"I will … when … so I become someone who …" The idea comes from <i>Atomic Habits</i>, and only the first blank is required.
</td>
<td width="50%" valign="top">
<img src="docs/anh/habit-detail.webp" alt="A habit panel with this month's calendar and the whole year in dots">
<h4>Your month and your year</h4>
Daily, on set weekdays, a few times a week, or several times a day. Set a lighter version for busy days.
</td>
</tr>
</table>

## Board

<img src="docs/anh/board.webp" alt="A board for a café booking app with sticky notes, a user flow, a hand-drawn wireframe, a mood board and a live task" width="100%">

A field notebook with no page edges. Write, draw, paste, connect, and move things around until the idea makes sense. The task card at the bottom left is the real task from your Inbox, so ticking it here ticks it there.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/board-interviews.webp" alt="Four sticky notes selected at once, with a button that says Turn into 4 tasks">
<h4>From talking to doing</h4>
Select a handful of notes and turn all of them into tasks at once, straight into the folder you choose.
</td>
<td width="50%" valign="top">
<img src="docs/anh/board-sketch.webp" alt="A hand-drawn box and cup with notes in handwriting">
<h4>Draw it badly, that's fine</h4>
Pens, highlighter, shapes, arrows that stick to things, handwriting, and photos you can paste in.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/board-templates.webp" alt="A new board offering templates such as Persona, Mind map, Weekly plan and Customer journey">
<h4>31 templates</h4>
Persona, mind map, weekly plan, customer journey, user flow and more, for when a blank page is too blank.
</td>
<td width="50%" valign="top">
<img src="docs/anh/board-folder.webp" alt="A folder of boards shown as thumbnails with the number of tasks left on each">
<h4>One board per project</h4>
Folders keep them tidy, and each board shows how many tasks are still open on it.
</td>
</tr>
</table>

## Profile

<img src="docs/anh/profile.webp" alt="A Profile page with experience, skills, highlights marked In CV, education, hobbies and level" width="100%">

A page about you that fills up while you work. Experience, skills, hobbies, and the results you're proud of, laid out in blocks you can rearrange. It's for showing other people, and for the evenings when you're not sure you've done anything at all.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/ask-result.webp" alt="After a big task is ticked, a small card asks: What was the result? One line is enough">
<h4>1. Finish something big</h4>
When a task took half a day or more, the app asks what came out of it. One line is enough, and you can skip it.
</td>
<td width="50%" valign="top">
<img src="docs/anh/results.webp" alt="A list of results, each one sentence, with the story behind the selected one">
<h4>2. It keeps the story</h4>
What you did, what was hard, who you worked with. Written down while you still remember it.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/files.webp" alt="A project's files shown as a wall of posters, wireframes, notes and photos">
<h4>3. Your work sits next to it</h4>
Each project opens as a wall of posters, wireframes, notes, videos and boards, read from the folder where they already live.
</td>
<td width="50%" valign="top">
<img src="docs/anh/myself.webp" alt="Importing a MYSELF.md file, which becomes blocks on the page">
<h4>4. Take it with you</h4>
Import an existing CV as text, or export the page as one Markdown file. Hand it to an AI to write your CV, or just keep it.
</td>
</tr>
</table>

## Real work, real levels

| You do | You get |
|---|---|
| A 15-minute task | 10 XP |
| A one-hour task | 40 XP |
| A full-day task | 320 XP |
| A habit, today | 10 XP |

XP follows the time you put in, so splitting a task into ten pieces earns nothing extra. **Nothing is ever taken away.** A late task or a broken streak costs you no points and gets you no lecture. Come back after a few days away and you get 20 XP for it.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/gifts.webp" alt="The level-up path with gifts at each level">
<h4>Gifts as you level up</h4>
Wallpapers, app icons, covers, countdown cards, outfits, eggs and widgets. There is something at every level up to 70.
</td>
<td width="50%" valign="top">
<img src="docs/anh/achievements.webp" alt="An achievement shelf with medals">
<h4>28 achievements</h4>
Four of them are secret. Put your favorites on the shelf on your Profile.
</td>
</tr>
</table>

### Somebody to feed

<table>
<tr>
<td width="52%"><img src="docs/anh/feeding.webp" alt="Dragging a treat to a leaf-eared bunny, which chews it and enjoys being petted"></td>
<td width="48%" valign="middle">

Your work also feeds a pet. Finished tasks give energy, energy buys treats, and treats help it grow. How you look after it decides what it grows into.

- **14 species**, 30 foods, 45 things to wear
- **6 short games**, and you can't lose any of them
- **44 rare moments** to catch it in
- **It never gets sick, dies or leaves**, even if you're away for a month

</td>
</tr>
</table>

<img src="docs/anh/rooms.webp" alt="Four rooms in the pet's home: kitchen, playroom, bathroom and bedroom" width="100%">

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/isle.webp" alt="Little Isle, where the pets live together">
<h4>Little Isle</h4>
Where they all live together. Decorate it, or send them out to explore.
</td>
<td width="50%" valign="top">
<img src="docs/anh/shop.webp" alt="The Shop, with a dwarf apple tree on stage and three discounted items">
<h4>A shop that takes no money</h4>
Desktop widgets, wallpapers, app icons, outfits and furniture for the isle, paid for with coins. Everyone who finishes work earns them, pet or no pet. Nothing here is sold for real money.
</td>
</tr>
</table>

## On your desktop

41 widgets you can pin straight to the Windows desktop. Thirty-one are there from the start. The other ten are just for fun, and come from the Shop or from leveling up.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/desk-focus.webp" alt="A desktop with a slim progress bar for the current task and Zét working on a laptop">
<h4>While you work</h4>
The current task, the time left, and Zét working next to you.
</td>
<td width="50%" valign="top">
<img src="docs/anh/desk-clear.webp" alt="A desktop with finished tasks, three for today, a month calendar and a small isle">
<h4>Between things</h4>
What's done, three things for today, this month, and your pets.
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/desk-evening.webp" alt="A desktop in the evening with a year heatmap, a gift jar and a card to close the day">
<h4>At the end of the day</h4>
Close the day and pick tomorrow's tasks. The jar fills with hours worked until it's time to buy yourself something real.
</td>
<td width="50%" valign="top">
<img src="docs/anh/desk-bar.webp" alt="The widget bar open at the side with Today, Pomodoro, habits and sticky notes">
<h4>One corner away</h4>
Rest the mouse in a corner and a bar slides out with today, a Pomodoro, your habits and quick notes.
</td>
</tr>
</table>

## On your phone

<img src="docs/anh/phones.webp" alt="Tasks, Habit, Board and Profile on an Android phone" width="100%">

All four parts, on Android phones and tablets. A tablet held upright uses the phone layout, and turned sideways it switches to the desktop one.

<img src="docs/anh/phone-home.webp" alt="Home screen widgets, a reminder on the lock screen, the Today list, and dark mode" width="100%">

14 home screen widgets, reminders you can answer from the lock screen, and light and dark themes. The app speaks English and Vietnamese.

## AI, only if you want it

Everything above works without AI. Connect one on your PC or your Android phone, and Zét, the yellow bolt in the corner, starts to talk back. It turns a spoken sentence into tasks, reschedules a group of them, or sketches a flow on a Board.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/anh/voice.webp" alt="A spoken sentence turned into a task with folder, date, time, priority and effort filled in">
<h4>Say it</h4>
"Tomorrow at three, call the client, urgent, probably an hour." Say it straight into the Add task bar, and the date, time and priority fill in by themselves. Name two things and you get two tasks. You check the result, then add it. Speech becomes text right on your device, on PC and on Android, once you pick the languages you speak and download a free voice pack, about 39 MB for English and 30 to 40 MB for each language you add. It works with no internet, and it can follow a sentence that mixes two of your languages. An API you choose usually hears mixed speech better, but it often costs money.
</td>
<td width="50%" valign="top">
<img src="docs/anh/zet-chat.webp" alt="Zét chat proposes moving two tasks to tomorrow and waits for a click on Do it">
<h4>Or ask Zét</h4>
Ask for a change and it shows you the plan first. Nothing moves until you press "Do it".
</td>
</tr>
</table>

- **Pick what it runs on.** On PC, use Codex or Claude Code if you have one, or an API you choose, such as OpenRouter or a local Ollama. On Android, use an API with your own key, stored encrypted on the phone. The app never switches to a paid API by itself.
- **Connect other tools over MCP.** Let an AI tool on your PC see, add and edit your tasks, lay out a whole board or write your Profile blocks, or let Zét use other systems. Both are off until you turn them on, and an outside tool can never permanently delete anything in the app.
- **Know what it sees.** When you message Zét, your question goes to the AI you picked, together with your open tasks and the board on screen, so it can answer. Nothing is sent before that.

## Download

| Your device | File | Notes |
|---|---|---|
| **Windows** | [**BlitzBlitz-cai-dat.exe**](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz-cai-dat.exe) | Installer, about 11 MB |
| **Windows**, no install | [BlitzBlitz.exe](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz.exe) | Open it and it runs |
| **Android 7 or later**, 64-bit | [BlitzBlitz.apk](https://github.com/RealDangTan/BlitzBlitz/releases/latest/download/BlitzBlitz.apk) | Phones and tablets |
| **macOS 13 or later**, beta | [BlitzBlitz.dmg](https://github.com/RealDangTan/BlitzBlitz/releases/download/v1.5.1-mac-linux-beta.1/BlitzBlitz.dmg) | Apple silicon and Intel |
| **Linux** x86-64, beta | [BlitzBlitz.AppImage](https://github.com/RealDangTan/BlitzBlitz/releases/download/v1.5.1-mac-linux-beta.1/BlitzBlitz.AppImage) or [BlitzBlitz.deb](https://github.com/RealDangTan/BlitzBlitz/releases/download/v1.5.1-mac-linux-beta.1/BlitzBlitz.deb) | Main window only, no desktop widgets yet |

The files aren't signed with a paid certificate, so Windows may say "Windows protected your PC". Click **More info**, then **Run anyway**. Android will ask whether to allow installs from this source. See [Releases](https://github.com/RealDangTan/BlitzBlitz/releases) for what changed in each version.

**The macOS and Linux builds are experimental.** The developer has neither machine, so if something breaks, please [open an issue](https://github.com/RealDangTan/BlitzBlitz/issues). Pull requests are welcome too.

- **First launch on macOS:** drag the app into Applications and open it. macOS will block it. Go to System Settings, then Privacy & Security, scroll down and click **Open Anyway**.
- **AppImage on Linux:** make it executable first, with `chmod +x BlitzBlitz.AppImage`.

What each one is missing is listed in [ADR 0012](docs/adr/0012-ban-mac-va-linux.md) (in Vietnamese).

To switch to English, open Settings, then General.

## Under the hood

About 128,000 lines of Rust, from the XP rules to every button on screen. It uses the web view already on your system instead of shipping a browser, which is why the installer stays small.

```mermaid
flowchart LR
  subgraph device["Your device"]
    ui["<b>ui</b><br/>Leptos, WebAssembly"] <--> shell["<b>shell</b><br/>Tauri 2: windows, tray,<br/>reminders, widgets"]
    shell --> core["<b>core</b><br/>rules for tasks, habits, XP, pets"]
    shell --> store[("<b>store</b><br/>SQLite")]
    shell --> files["<b>files</b><br/>reads folders in place"]
    shell --> ai["<b>ai</b><br/>Codex, Claude, API, MCP"]
    shell --> sync["<b>sync</b><br/>encrypts, merges field by field"]
  end
  sync <-. "encrypted, optional" .-> server["<b>server</b><br/>your own Cloudflare<br/>Durable Object"]
  server <-. "encrypted" .-> other["Your phone or tablet"]
```

If two devices edit the same task while offline, the app merges field by field. Rename it on one, move the date on the other, and both changes survive. You won't find a "conflicted copy" anywhere.

More than 900 tests run on GitHub Actions. On top of those, robots open the real Windows app, click through every screen in a browser, and wait for a reminder to ring on an Android emulator.

The developer docs are in Vietnamese:

| To read about | Go to |
|---|---|
| Running a draft build, editing, building | [docs/phat-trien.md](docs/phat-trien.md) |
| How the interface is written | [ui/README.md](ui/README.md) |
| What the app does and why | [docs/context.md](docs/context.md) |
| Technical decisions | [docs/adr/](docs/adr/) |
| Rules of the pet game | [docs/game-nuoi-thu.md](docs/game-nuoi-thu.md) |
| The Android build | [docs/android.md](docs/android.md) |
| Names used in the code | [GLOSSARY.md](GLOSSARY.md) |

## Support the project

BlitzBlitz is free, and every feature works whether you chip in or not. If it helps you, you can buy me a coffee:

- **[GitHub Sponsors](https://github.com/sponsors/RealDangTan)**
- **[Buy Me a Coffee](https://buymeacoffee.com/ledangtan53)**
- **Bank transfer in Vietnam:** Techcombank, account `8383838354`, or scan this VietQR code with your banking app.

<img src="ui/app/assets/support/techcombank.svg" alt="VietQR code for a transfer to Techcombank account 8383838354" width="220">

The same links and code are in the app, under Settings, then General.

## Credits

Built on [Tauri](https://tauri.app), [Leptos](https://leptos.dev), [SQLite](https://sqlite.org) and [TinyASR](https://github.com/dkaraush/tinyasr) by Telegram, under the [Apache License 2.0](vendor/tinyasr/LICENSE). Icons by [Lucide](https://lucide.dev). Fonts are Baloo 2, Nunito, Patrick Hand, Inter and Shantell Sans, under the OFL.

<sub>The people, cafés and projects in the pictures are sample data.</sub>
