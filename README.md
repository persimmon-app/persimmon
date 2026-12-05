<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/logo-dark.svg">
  <img src=".github/logo-light.svg" width="96" height="96" alt="Persimmon's logo: a persimmon in three steps, outline, half-tone and solid, under a two-leaf cap">
</picture>

# Persimmon

**The conversion layer for your desktop. Scriptable, offline, everywhere.**

An open-source file conversion toolkit for Linux, Windows and macOS. Everything runs locally; there is no network code in the build.

> Version 0.6: interaction and polish. The app shows what it's doing and answers what you do, with every action in a menu and its shortcut, beside watch folders, Finder's right-click menu, the format wheel, Photos and the command line. Both convert and compress images, audio and video; make, merge, split and render PDFs; and extract and create archives.
>
> **macOS comes first.** The engine and CLI are platform-neutral and build on all three from the first commit, but the GUI and shell integration are built out on macOS through to v1.0 before Windows and Linux begin.

## Scope

**In:** convert, compress, extract, merge, split, batch rename, metadata control, OCR, watch folders, CLI.

**Out:** editing, timelines, colour grading, cloud sync, accounts, AI features, mobile.

This boundary is a decision, not an oversight.

## Installing

### The macOS app

Each [GitHub Release](https://github.com/persimmon-app/persimmon/releases) from 0.2.0 has `Persimmon-<version>-arm64.dmg`, with a `.sha256` checksum beside it. It needs macOS 14 or later on Apple silicon, and nothing else: FFmpeg, libvips and libarchive are inside the app. Open the DMG and drag Persimmon to Applications.

The app isn't signed yet. macOS blocks apps from developers it doesn't know. Open Persimmon once: macOS refuses. Close that message, but not with **Move to Trash** (on macOS 15 or later, choose **Done**). Then, within the hour, go to System Settings → Privacy & Security, scroll to Security, and choose **Open Anyway**. macOS asks you to confirm once more, and may ask for your password (or Touch ID), then Persimmon opens. Or clear the quarantine flag in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/Persimmon.app
```

Updates: download the new DMG from the Releases page. Persimmon never checks for updates itself (it has no network code). Each update is a new unsigned build, so macOS asks again for any folder a watch rule reads (Desktop, Documents, Downloads). Open Persimmon after updating; a rule that can't read its folder says so until you allow it. Its settings, presets and history live in `~/Library/Application Support/Persimmon`. Each release also carries `Persimmon-<version>-sources.tar`, the source of everything the app bundles, and FFmpeg's configure line.

Beside its window, the app reaches files where they are: watch folders (under Automation in the sidebar), Convert with Persimmon and Open in Persimmon in Finder's right-click menu under Services, the format wheel (hold ⇧ while dragging files; it's off until you turn it on in Settings → Finder & menus), and photos dragged straight from Photos, which give their originals. It converts several files at once, and a preset can use the Mac's hardware video encoder.

### Release archives

Each [GitHub Release](https://github.com/persimmon-app/persimmon/releases) has one archive per platform, each with a `.sha256` checksum beside it. Every archive holds `prsm`, this README, the licence, `THIRD-PARTY.md` and `THIRD-PARTY-LICENSES.html`.

| Archive | For | Install first |
|---|---|---|
| `prsm-<version>-aarch64-apple-darwin.tar.gz` | macOS 14 or later, Apple silicon | `brew install vips libarchive ffmpeg` |
| `prsm-<version>-x86_64-apple-darwin.tar.gz` | macOS 14 or later, Intel | `brew install vips libarchive ffmpeg` |
| `prsm-<version>-x86_64-unknown-linux-gnu.tar.gz` | Ubuntu 26.04 or later, x86-64 | `sudo apt-get install libvips42t64 libheif-plugin-libde265 libheif-plugin-dav1d libheif-plugin-aomenc libarchive13t64 ffmpeg` |
| `prsm-<version>-x86_64-pc-windows-msvc.zip` | Windows 10 or later, x86-64 | `winget install Gyan.FFmpeg` |

The macOS and Linux binaries link the system's libvips and libarchive, so **without those installed, `prsm` won't start at all**. FFmpeg is needed only for audio and video; without it, those conversions fail with `BACKEND_MISSING` and everything else works. The Windows build has no image conversions and no RAR extraction yet: those fail with `BACKEND_MISSING`.

The binaries aren't signed. On macOS, after unpacking, clear the quarantine flag once, or Gatekeeper refuses to run `prsm`:

```sh
xattr -d com.apple.quarantine prsm
```

Then put `prsm` somewhere on your `PATH`, such as `/usr/local/bin` or `~/.local/bin`.

### With Cargo

```sh
brew install vips libarchive pkgconf    # macOS; on Debian and Ubuntu, the -dev packages under Building
export PKG_CONFIG_PATH="$(brew --prefix libarchive)/lib/pkgconfig"   # macOS: Homebrew keeps libarchive out of pkg-config's sight
cargo install persimmon-cli
```

Without libvips and libarchive, use `cargo install persimmon-cli --no-default-features`: image conversions and RAR extraction then fail with `BACKEND_MISSING`, and everything else works.

## Building

You need Rust; the version is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) and `rustup` installs it on first use.

Images go through [libvips](https://www.libvips.org/) 8.15 or later, which must be installed first. On Debian and Ubuntu, the libheif plugins read HEIC and AVIF and write AVIF:

```sh
brew install vips                    # macOS
sudo apt-get install libvips-dev libheif-plugin-libde265 libheif-plugin-dav1d libheif-plugin-aomenc   # Debian and Ubuntu
```

Then:

```sh
cargo build --release
./target/release/prsm --version
```

RAR archives are read by [libarchive](https://www.libarchive.org/)'s own reader (never unRAR), which must be installed too: `brew install libarchive` on macOS, `sudo apt-get install libarchive-dev` on Debian and Ubuntu. ZIP, TAR (plain, gz, bz2, xz, zst) and 7z need nothing installed.

A default build links libvips and libarchive, so it won't start where they aren't installed. To build without them, add `--no-default-features`. Image conversions and RAR extraction then fail with `BACKEND_MISSING`; everything else works.

Audio and video go through [FFmpeg](https://ffmpeg.org/) 7 or later, which `prsm` runs as a separate program; it is never built in. `prsm` uses the `ffmpeg` on your `PATH`, with `ffprobe` beside it, or the one you name with `--ffmpeg <path>`:

```sh
brew install ffmpeg                  # macOS
sudo apt-get install ffmpeg          # Ubuntu 26.04 or later, Debian 13 or later
winget install Gyan.FFmpeg           # Windows
```

Without it, everything else still works, and audio and video conversions fail with `BACKEND_MISSING` and the install command.

`--hardware` encodes H.264 and HEVC with the Mac's hardware encoder (VideoToolbox) where FFmpeg has it; where it doesn't, or the encoder refuses a video, `prsm` uses software and says so on the result line.

PDFs need nothing installed: reading, rendering and writing them is built in. Turning images other than JPEG into a PDF uses libvips, like other image conversions.

The workspace has four crates. `persimmon-core` is the engine, platform-neutral by rule. `persimmon-cli` builds the `prsm` binary. `persimmon-app` is the macOS app; elsewhere it builds as an empty stub. `persimmon-corpus` generates the test files and is never published. CI builds and tests the workspace on macOS, Windows and Linux on every push. See [`CONTRIBUTING.md`](CONTRIBUTING.md) before sending a change.

### The macOS app

The app is a [Tauri](https://tauri.app/) shell over the engine, with its interface in [`crates/persimmon-app/ui`](crates/persimmon-app/ui) (Svelte and TypeScript). It needs Node 22 as well as the libraries above. A development build links the libraries Homebrew installed and uses the FFmpeg on your `PATH`:

```sh
npm ci --prefix crates/persimmon-app/ui
cd crates/persimmon-app && ui/node_modules/.bin/tauri build --debug --bundles app
```

The DMG a release ships is built by the scripts in [`crates/persimmon-app/packaging`](crates/persimmon-app/packaging), the same way on a Mac as in the release workflow. They download pinned, checksummed sources and build libvips, libarchive and a static FFmpeg from them for macOS 14, so they need Homebrew's `meson`, `ninja`, `cmake` and `pkgconf`:

```sh
bash crates/persimmon-app/packaging/build-libs.sh
bash crates/persimmon-app/packaging/build-ffmpeg.sh
bash crates/persimmon-app/packaging/bundle.sh target/native dist
```

## Using it

```sh
prsm convert holiday.heic --to jpeg              # holiday.jpg, next to the original
prsm convert *.png --to webp --quality medium    # low, medium, high (the default) or max
prsm convert photo.jpg --to webp --max-size 2048 # shrink so the long edge is at most 2048 px
prsm convert photo.jpg --to png --strip-metadata # drop EXIF, XMP and colour profiles (colours go to sRGB first)
prsm compress scan.png                           # "scan (compressed).png", only if it's smaller
prsm convert clip.mov --to mp4                   # copies the video stream when MP4 already takes it: fast and lossless
prsm convert clip.mov --to mp4 --preset small    # HEVC: smaller, slower. --preset compatible is H.264, which plays anywhere
prsm convert clip.mov --to webm                  # VP9 and Opus; --preset small makes AV1
prsm convert clip.mov --to mp4 --hardware        # the Mac's hardware encoder: much faster, slightly larger
prsm convert talk.mp4 --to m4a                   # just the audio
prsm convert clip.mp4 --to gif --max-size 480    # an animated GIF, at most 480 px on the long edge
prsm compress clip.mp4                           # re-encoded, kept only if it's smaller
prsm convert ~/Pictures/trip --to webp           # every image directly inside the folder; add --recursive for its subfolders too
prsm convert --to webp --jobs auto ~/Pictures/export  # several files at once, one per performance core
prsm info clip.mov                               # duration, codecs, size and what it can become
prsm convert scan.jpg --to pdf                   # one page per image; JPEGs go in untouched, without their EXIF or GPS
prsm merge --to pdf a.pdf photo.jpg b.pdf        # merged.pdf, pages in argument order
prsm split report.pdf --pages 1-3,7-             # "report (pages 1-3,7-).pdf"
prsm convert report.pdf --to png                 # one PNG per page at 150 dpi, in a folder named report
prsm convert report.pdf --to jpeg --pages 2      # just page 2: "report (page 2).jpg"
prsm extract photos.zip                          # a folder "photos" next to it; never "photos/photos"
prsm extract src.tar.zst --out ~/src             # ZIP, TAR, TAR.GZ/BZ2/XZ/ZST, 7z and RAR
prsm merge --to zip notes/ photo.jpg             # merged.zip; also --to tar.gz
prsm convert clip.mov --to mp4 --dry-run         # show what would be written, write nothing
prsm watch ~/Inbox --to webp --then-move ~/Inbox/done   # convert what lands in a folder, until ctrl-c
```

`prsm` never overwrites a file unless you pass `--overwrite`. A clash becomes `name (1).ext`; a folder (rendered pages, an extracted archive) is never replaced, even with `--overwrite`. Extracting never writes outside its folder: an archive with an absolute path, a `..`, or a path through a link fails as a whole, and nothing is written. Output goes next to each source unless `--out <dir>` says otherwise. Ctrl-C stops a video at once and a PDF after the page it's on, lets an image in progress finish, skips the rest, and leaves no partial files behind. Closing the terminal or sending SIGTERM does the same. A second Ctrl-C quits at once and may leave a `.part` file. On a terminal, audio, video and PDFs show their progress as they convert.

**A folder** given to `convert` or `compress` stands for the files directly inside it, in name order, and with `--recursive` for the files in its subfolders too. Each output goes next to its source, so the folder's structure is kept (with `--out`, they all go in that one folder, numbered on a clash). Hidden files are left out. Files that can't become the target, or can't be compressed, are skipped and counted on a last line such as `3 files skipped: can't become WebP`; a skip never changes the exit code. A folder with nothing to convert fails like an unsupported file.

**Watching a folder:** `prsm watch <folder> --to <format>` converts each file that lands in the folder, one at a time, until you press Ctrl-C. Nothing already there is touched unless you add `--existing`. A file is converted once it has stopped growing for 2 seconds (`--no-wait` converts it as soon as it appears). Names ending in `.part`, `.download`, `.crdownload` or `.tmp` are never touched, so a download is converted only once it finishes. Hidden files, Finder's litter and files that don't match are left alone. `--match "*.jpg,*.png"` says which files to convert; the default is every kind that can become the target. Results go in a `converted` folder inside the watched one, or wherever `--out` says, and a clash is numbered, never overwritten. `--then-move <dir>` moves each original there once its result is safely written. Neither of those folders is ever watched, so nothing converts twice, and `--out` can't be the watched folder itself. A file converts once per run; one that fails prints its error, stays where it is, and isn't tried again until it changes. `--recursive` watches the subfolders too, and results (and moved originals) keep the subfolder they came from. If the folder goes away, as when a drive is unplugged, `prsm watch` waits for it to come back. Ctrl-C stops it and exits 0.

**Several at once:** `--jobs <n>` (or `--jobs auto`) on `convert`, `compress` and `extract` works on that many files at the same time; video and audio still go one at a time, since FFmpeg already uses every core. Results still print in the order you gave the files, and the exit code is still the first failure's. The default is one at a time.

`prsm formats` lists every conversion, and `prsm info <file>` says what a file is and what it can become.

## The app

### Keyboard shortcuts

Every shortcut is in the menu bar too, and each item is greyed out when it doesn't apply.

| Menu | Item | Shortcut |
|---|---|---|
| Persimmon | Settings… | ⌘, |
| Persimmon | Quit Persimmon | ⌘Q |
| File | Add Files… | ⌘O |
| File | New Watch Rule… | ⇧⌘N |
| File | Drop Window | ⌥⌘D |
| File | Close Window | ⌘W |
| Edit | Select All (every row, when the queue has focus) | ⌘A |
| Convert | Convert, Compress, Extract, Combine | ⌃⌘1 – ⌃⌘4 |
| Convert | The first nine presets | ⌘1 – ⌘9 |
| Convert | Start | ⌘↩ |
| Convert | Cancel (the active row, else the first running one) | ⌘. |
| Convert | Cancel All | ⌥⌘. |
| Convert | Retry | ⌘R |
| Convert | Reveal in Finder | ⇧⌘R |
| Convert | Clear Finished | ⇧⌘K |
| Convert | Undo Last Batch | ⌥⌘Z |
| Convert | Scan Now (the watch rule with focus) | ⇧⌘S |
| Convert | Pause or Resume Rule (the watch rule with focus) | ⇧⌘P |
| View | Queue | ⌘0 |
| View | History | ⌘Y |
| View | Watch Folders | ⇧⌘Y |
| Window | Minimize | ⌘M |

In the queue, ↑ and ↓ move the selection, ⇧ with them extends it, ⌫ removes the selected rows, and Esc clears the selection.

### The format wheel

Hold ⇧ while dragging files, anywhere, and the formats they can become appear around the pointer. Let go over one and they convert to it; let go in the middle and they go to the queue instead. Esc puts it away. It's off until you turn it on in Settings → Finder & menus (or Convert → Format Wheel). It needs no Accessibility or Input Monitoring access. The first time you turn it on, macOS asks whether Persimmon may send notifications, so a conversion that fails while the window is closed can tell you. Finder's Convert with Persimmon shows the same wheel, whether the ⇧-drag is on or not.

### Finder's Services

In Finder, select files or folders and right-click → Services:

- **Convert with Persimmon** shows the format wheel at the pointer for the selected files. Pick a format and they convert.
- **Open in Persimmon** adds the files to the queue and brings the window forward.

To show or hide them, or give them a shortcut, open System Settings → Keyboard → Keyboard Shortcuts → Services (Settings → Finder & menus has a button that opens it).

## Exit codes

`prsm` exits with a stable code for every kind of failure, so scripts can tell them apart. These codes are a public contract: once v0.1.0 ships, a code never changes meaning and is never reused.

| Error code | Exit | Meaning |
|---|---|---|
| — | 0 | Every input succeeded |
| `INTERNAL` | 1 | A bug in Persimmon |
| `USAGE` | 2 | The command line is wrong: an unknown flag, a missing argument, a bad page range |
| `UNSUPPORTED_INPUT` | 3 | The input isn't a file type Persimmon reads, it's a folder, an image is over the 500-megapixel limit, or a PDF or archive is password-protected |
| `BACKEND_MISSING` | 4 | A tool the conversion needs isn't installed or is too old, such as FFmpeg (7 or later, with the needed encoder), or this `prsm` was built without image or RAR support (libvips, libarchive) |
| `CORRUPT_INPUT` | 5 | The file is empty, truncated, or doesn't match its type, or an archive has an unsafe path |
| `OUTPUT_NOT_WRITABLE` | 6 | The output folder can't be written to; `--out <dir>` is the fix |
| `INPUT_NOT_FOUND` | 7 | The input path doesn't exist |
| `UNSUPPORTED_CONVERSION` | 8 | The input type can't become the requested type; `prsm formats` lists what can |
| `OUTPUT_EXISTS` | 9 | The output appeared while the job ran, and `--overwrite` wasn't given |
| `CANCELLED` | 130 | The job was cancelled (the shell convention for Ctrl-C) |

Exit 10 was `NOT_IMPLEMENTED` before every backend existed. It is retired and never reused.

### Batches

When a command takes several inputs, `prsm` keeps going after a failure. It exits 0 only if every input succeeded. Otherwise it exits with the code of the **first failing input, in argument order**. The one exception is cancelling: a batch you cancel exits 130, even if an input before it failed, so a script can always tell it was interrupted. `prsm watch` is different: Ctrl-C is how you stop it, so it exits 0, and a file that fails while watching doesn't change that. Only the first input that was cancelled or skipped gets a `cancelled` line.

### Error messages

Errors go to stderr as `prsm: {file}: {reason}`, followed by `  fix: {fix}` on the next line when there is one.

## Where things are

| File | What it is |
|---|---|
| [`crates/`](crates) | The Rust workspace: `persimmon-core`, `persimmon-cli` (`prsm`), `persimmon-app` (the macOS app, with its interface in `ui/` and its packaging scripts in `packaging/`) and `persimmon-corpus` (test files). |
| [`THIRD-PARTY.md`](THIRD-PARTY.md) | Licence inventory of everything bundled or linked. |
| [`CHANGELOG.md`](CHANGELOG.md) | What changed in each release. |

## Licence

GPL-3.0-or-later — see [`LICENSE`](LICENSE). The CLI binary is `prsm`, not `psm`, because macOS already ships `/usr/bin/psm`.

