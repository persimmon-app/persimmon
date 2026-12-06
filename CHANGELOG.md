# Changelog

Every release of Persimmon and what changed in it. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.6.0] - unreleased

Interaction and polish. Persimmon's app now shows what it's doing and answers what you do: every control has hover, pressed and focus states, the mode you're in is always visible, messages come and go, and every action is in a menu with its shortcut. `prsm` and `persimmon-core` are unchanged; their version follows the app's.

### Changed

- Persimmon has its logo: a persimmon in three steps, from outline to solid, under a two-leaf cap. It's the app and Dock icon, and its mark is in the title bar, the empty queue, the drop window and About.
- Every button, chip, switch and sidebar item answers hover, a press and keyboard focus, and the app uses one switch, one chip and one meaning per icon throughout. Native checkboxes and radios take Persimmon's colour.
- The window has one title bar, with the title centred and Settings a click away, and each view has its own toolbar: the queue's, History's search and filters, and Watch folders' New rule.
- The current mode is always checked, in the sidebar and the Convert menu. The toolbar shows the control for the rows' job, the button says what Start will do and to how many files, and changing the mode with rows queued says what changes.
- The empty queue changes with the mode, and a new install's card, the upgrade tip and the permission sentence tell one story.
- Messages have a kind and a lifetime: confirmations fade, warnings stay until you act, and applying a preset says so. The status bar is tidier, with Offline apart and Undo as a link.
- The queue: the selection and the active row can be seen, format chips line up, finished rows stay quiet, and a failure says why in plain words with the fix one click away. A Compress row has its own quality.
- A long queue can be filtered, finished rows cleared (⇧⌘K) and everything cancelled (⌥⌘.).
- Rows still arriving from Photos or another app say what they're waiting for and how to act; a file that can't become the format you picked waits in the queue for one.
- Progress, new rows and changes of state move, unless Reduce Motion is on.
- File, Convert, View and Help menus hold every action and shortcut, greyed out when they don't apply, with checks that follow the window.
- One dialog for every question, with a title, Cancel as the safe default and a clear destructive answer.
- Watch rules fold into one line with a status chip and a real switch, in the accent only while converting. A rule that stopped working looks like it, says why and offers the fix. Scan now says what it found. The rule editor shows `~` paths and its command, with Copy.
- The preset editor shows unsaved edits, reverts them, and asks before discarding or deleting.
- Settings explains every option, Finder & menus has two clear groups, and Engines shows a card per engine: bundled, found or missing, and what it's for.
- History shows the first five files of a batch and "and N more", puts notes on their own line, and doesn't offer Retry where it can't.
- The format wheel reads in two lines in its middle, shows its keys, offers your recent formats while it reads the files, and shows the choice it took before it goes. When nothing fits, a drop still lands in the queue. It offers formats for files still coming from Photos or Mail, by their type. It sits centred on the pointer, even near a screen's edge.
- Convert with Persimmon's wheel works by keyboard and VoiceOver: arrows choose, 1–6 pick, Return converts, Esc cancels.
- The drop window names what a drop will do and how many it added, moves by its grip and stays where you put it, hides by its ×, floats below system alerts, and lights up for a Photos drag.
- Notifications say which file failed and why and where the work came from, and lead to History. A file the wheel or the drop window couldn't take asks for your attention, in the window or a notification. The Dock counts what's running.

### Fixed

- A watch rule whose folder was unplugged during a conversion looked as if it were working.
- Scan now could start a second watcher over the first, and queue a file that was already converting.
- A removed watch rule's status could come back for a moment.
- Undoing a removed rule's batch left a stray record file behind.
- Each file from a Photos drag on the wheel saved your settings again.
- Building `prsm` from source on macOS failed to link libvips unless `PKG_CONFIG_PATH` named Homebrew's libarchive, and setting it after a failed build didn't help. It now builds either way.

## [0.5.0] - 2026-11-29

The beta. Persimmon reaches files where they are: watch folders, Finder's Services, the format wheel, Photos' originals, and several files at once. Please report what makes you stop trusting it.

### Added

- Folders as inputs to `prsm convert` and `prsm compress`: a folder stands for the files directly inside it, and `--recursive` adds its subfolders. Files that can't become the target are skipped and counted on a last line, such as `3 files skipped: can't become WebP`.
- A folder dropped on the app adds the files in it.
- `--jobs <n>` and `--jobs auto` on `convert`, `compress` and `extract` work on several files at once. Results still print in the order you gave the files. The default is still one at a time.
- The app converts several files at once, up to one per performance core.
- `prsm watch <folder> --to <format>` converts each file that lands in a folder, until Ctrl-C, which exits 0. A file converts once it has stopped growing for 2 seconds, and partial downloads are never touched. Results go in `converted` inside the folder unless `--out` says otherwise, and that folder is never watched. `--then-move <dir>` moves each original there once its result is safely written. A failed file isn't tried again until it changes, and a folder that goes away is waited for. The other flags are `--match`, `--recursive`, `--existing` and `--no-wait`.
- Watch folders in the app, under Automation in the sidebar. Each rule says which files to match, what to convert them to (with a preset if you like), where results go, and whether to move each original to a done folder after it converts. Rules keep working while the window is closed. Files that arrived while Persimmon wasn't running are converted when it starts, and no file is converted twice. A rule reads its folder when you save it, so macOS asks for access then. Each rule shows what it's doing, its last failure and its `prsm watch` command, which copies with one click.
- Start at login: Persimmon opens with no window and its watch rules run. It's in Settings → General and at the foot of the Watch folders view.
- Notifications for watch folders: one summary when a rule's files stop arriving, such as "~/Inbox — 23 of 24 converted, 1 failed", with Show files and Undo. "Notify on every file" adds one per file. Persimmon asks for permission when you save your first rule, and when notifications are off, History still has every result.
- Watch batches in History, tagged WATCH. Undoing one moves its results to the Trash and puts each moved original back where it was, unless something else is there now or the original changed, and it names each file it left. Undo Last Batch (⌥⌘Z) never undoes a watch batch: it means the newest batch you started.
- Quitting with active watch rules asks first: "Watch folders stop while Persimmon is closed. Quit anyway?"
- The drop window floats over full-screen apps and on every Space, and dropping on it never takes focus from the app you're dragging out of.
- A photo or video dragged from Photos gives its original, in the drop window and the main window. The row says "Getting the original from Photos…", then "Downloading from iCloud…" while an iCloud-only original comes down, with Cancel. The converted file goes to your output folder, or `~/Downloads/Persimmon`, never next to the original inside the library.
- Convert with Persimmon and Open in Persimmon in Finder's right-click menu, under Services, for any file or folder. Open adds the files and brings the window forward; Convert shows the format wheel at the pointer, for the selected files. Conversions started from Finder are tagged FINDER in History, and a notification says when one fails while Persimmon isn't in front.
- Settings → Finder & menus says where the two Services are and how to show or hide them.
- The format wheel: hold ⇧ while dragging files anywhere, and six formats they can all become appear round the pointer, the ones you used last first. Drop on a format to convert to it at once, or on the middle to add the files to the queue without starting. Esc, or letting go anywhere else, cancels, and the drag carries on as usual. It works for photos dragged from Photos too, and asks for no permission. A file still arriving that turns out unable to become the format you dropped it on waits in the queue for you to pick one. It's off until you turn it on, from the first-run card's Show me or Settings → Finder & menus. Wheel conversions are tagged WHEEL in History, and a notification says when one fails while Persimmon isn't in front.
- A new install's empty queue introduces the wheel, with Show me and Not now, and lists the ways in. Someone who had Persimmon before gets a one-time tip about the wheel instead. The empty queue also has a card for Finder's Convert with Persimmon.
- `--hardware` on `convert`, `compress` and `watch` encodes H.264 and HEVC with the Mac's hardware encoder (VideoToolbox): much faster, with slightly larger files. Where FFmpeg has no hardware encoder, or it can't encode a video, `prsm` uses software and the result line says so, such as `clip.mov → clip.mp4 (hardware encoder unavailable — used software)`. It's never on unless you ask.
- Presets for Convert to MP4 or MOV, and for Compress, can use the hardware encoder: "Use hardware encoder when available — faster, slightly larger files". A row that fell back to software says so, and so do History and a watch rule's per-file notifications. Settings → Engines shows which codecs VideoToolbox makes.
- The app's bundled FFmpeg includes VideoToolbox.

### Added: in the engine (`persimmon-core`)

- `pool`: `Pool`, `Limits`, `Lane`, `Priority` and `Jobs`, the bounded pool that decides how many tasks run at once.
- `execute_in` runs a plan's tasks in parallel within a pool and still reports them in task order.
- `Claims` and `Job::plan_claimed`, so jobs planned apart never take the same output name.
- `Pool::want`, so a front end's queued work keeps background work from taking a free slot ahead of it.
- `watch`: `WatchSpec`, `Watcher`, `Change`, `Patterns`, `Timing` and `Stamp`. The watcher turns file events into settled, matched files, each converted once.
- `original`: `move_original`, `restore`, `Moved` and `NotRestored`, to move an original after success and move it back on undo.
- `watch::files_in`: the files a watcher would pick up from a folder now, with the same filters.
- `error::Note` and `NoteKind`: something a finished task says beside its result, such as `UsedSoftware` when hardware encoding fell back to software.

### Changed (engine, breaking)

- `JobOptions::recursive` is a new field.
- `FixKind::IncludeSubfolders` and `FixKind::ChooseDoneFolder` are new variants.
- `Job::plan` expands folders for convert and compress.
- `Plan::skipped` is a new field.
- `JobOptions::hardware` is a new field.
- `Done::Noted(Note)` is a new variant, and `Done` is no longer `Copy`.
- `Outcome::WrittenNoted(PathBuf, Note)` is a new variant: written, with a note.
- `FfmpegInfo::hardware` is a new field: the codecs this FFmpeg's hardware encoders make.

### Known limitations

- The app is unsigned: macOS asks you to allow it once, and asks again for any folder a watch rule reads after each update (see the README).
- The format wheel hasn't been tried on a second display or on macOS 14 yet. It's off until you turn it on.
- Finder's Services haven't been tried on macOS 14 yet.
- The app is Apple silicon only, and needs macOS 14 or later.
- Video and audio still run one at a time.

## [0.2.0] - 2026-11-16

The first release of the macOS app, and `prsm` 0.2.0. This is an alpha: its purpose is to find bugs, so please report what you run into.

### Added: Persimmon.app for macOS

- A DMG for Apple silicon Macs with macOS 14 or later, `Persimmon-0.2.0-arm64.dmg`, with FFmpeg, libvips and libarchive inside the app. Nothing else needs installing.
- **Modes:** Convert, Compress, Extract (archives), and Combine (images and PDFs into one PDF, or files into a ZIP or tar.gz, in an order you set).
- **Ways in:** drop files on the window, on the Dock icon, or on the floating drop window (⌥⌘D, on every Space); or use Open With. Persimmon is the default only for types no other app on your Mac opens.
- **The queue:** each file shows its source and target format, progress, and a reason and a fix in the app's own words when it fails. Each row offers Cancel, Retry or Reveal in Finder as its state allows.
- **Presets:** Web image, Email video and Archive quality, plus your own, each showing the `prsm` command it amounts to. ⌘1–⌘9 pick them.
- **History:** 30 days of batches, searchable, with Reveal, Retry and undo. Undo moves a batch's outputs to the Trash and leaves alone any output changed since.
- **Settings:** General, Output (beside the original, or a folder of your choice, with a fallback folder for originals that can't be written beside, such as the Photos library or Mail), Presets, Engines, Privacy, and About & licences, which links to the sources of everything bundled.
- Light and dark appearance, keyboard operation and VoiceOver labels.
- No network code, as in `prsm`: no update check, no telemetry, no account.

### Added: in the engine (`persimmon-core`)

- An optional `serde` feature for the types the app sends to its window.
- Fixes carry a kind (`FixKind`), so a front end can word them its own way.
- `Backends::with_ffmpeg` to use a given FFmpeg, and `Backends::ffmpeg_info` to report which one.
- `PlanMode::Preview`, planning that creates no folders and writes nothing.
- An optional fallback folder for sources whose own folder can't be written.

### Changed: in the engine (`persimmon-core`), breaking for code that uses it

- `Error::fix` is now an `Option<Fix>` (a kind and the text) instead of an `Option<String>`. `Error::fix_text()` gives the text, and `Error::with_fix` still takes a string.
- `OutputPolicy` has a new public field, `OutputPolicy::fallback`, so code that builds it field by field needs to add it (or use `..Default::default()`).

### Fixed

- A dry run now reports an `--out` that is an existing file.

### Changed: in `prsm`

- Nothing in `prsm`'s commands, flags, output or exit codes, apart from the fix above.

### Known limitations

- The macOS app is unsigned in this alpha: macOS asks you to allow it once (see the README).
- The app needs macOS 14 or later on Apple silicon. There's no Intel build of the app.
- There's no updater: new versions come from the Releases page.
- Jobs run one at a time, in the app as in `prsm`.

## [0.1.0] - 2026-11-11

The first release: the engine and the `prsm` command line.

### Added

- `prsm convert`, `prsm compress`, `prsm info`, `prsm extract`, `prsm merge`, `prsm split` and `prsm formats`.
- **Images**, through libvips: read JPEG, PNG, WebP, HEIC/HEIF, TIFF, GIF (first frame), AVIF and BMP; write JPEG, PNG, WebP, AVIF and TIFF. `--quality`, `--max-size` and `--strip-metadata`, with colour profiles converted to sRGB first. A 500-megapixel limit is checked before decoding.
- **Audio and video**, through a system FFmpeg 7 or later run as a separate program: MOV, MP4, MKV, WebM and AVI in; MP4, WebM, MOV, GIF, MP3, AAC/M4A, WAV, FLAC and Opus out. Streams are copied when the target takes them; `--preset compatible` and `--preset small` re-encode. Progress is shown on a terminal. FFmpeg may only open local files.
- **PDF**, built in: images to PDF (JPEGs go in untouched, without their metadata), PDF pages to PNG or JPEG at 150 dpi, merge, and split by page range.
- **Archives**: extract ZIP, TAR (plain, gz, bz2, xz, zst), 7z and RAR/RAR5 (RAR through libarchive's own reader); create ZIP and tar.gz. An archive with an unsafe path fails as a whole, and nothing is written.
- Output goes next to each source, or under `--out <dir>`. Nothing is overwritten unless `--overwrite` is given; a clash becomes `name (1).ext`. Every file is written to a temporary name and renamed into place, so a failed or cancelled job leaves nothing behind.
- Ctrl-C, SIGTERM and closing the terminal cancel cleanly.
- Every error names the file, the reason and, where there is one, the fix.

### Exit codes

Exit codes are stable from this release, and each code keeps its meaning for good. The table is in the README. Exit 10 is retired and never reused. A cancelled batch exits 130, even when an earlier input failed.

### Known limitations

- Jobs run one at a time.
- The Windows build has no image conversions and no RAR extraction.
- The release binaries are unsigned. On macOS, the README gives the one-line quarantine workaround.
- The macOS and Linux release binaries link the system's libvips and libarchive, so those must be installed for `prsm` to start. FFmpeg is needed only for audio and video.
