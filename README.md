# treeFM

A freestanding, lightweight Linux terminal file manager written in Rust.

## Interface previews

Reconstructed illustrations of the interface using sample files; not live application captures.

![Filesystem tree](docs/screenshots/tree.png)


![Trash browser](docs/screenshots/trash.png)

## Features

- Direct Linux system calls, no Rust standard library, libc, external Rust crates or heap allocator.
- Expandable filesystem tree, home and root navigation, filename search and hidden files.
- File-type colors, metadata and text previews.
- Native PNG/JPEG and looping GIF previews via QGSP.
- Enter-based selection, XDG Trash moves, and confirmed permanent deletion.
- Case-insensitive alphabetical ordering of files and directories at every expanded tree level.

## Performance

Development measurements on Gentoo Linux, Apple M2 (AArch64):

| Metric | Original | Lite |
|---|---:|---:|
| RSS | 2016 KiB | 64 KiB |
| PSS | 655 KiB | 64 KiB |
| Private dirty | — | 48 KiB |

96.8% measured RSS reduction. Terminal and QGSP memory excluded. Measurements predate the final root-navigation patch; final release usage may differ.

## Installation

Requires Linux, Rust, a compatible linker and Bash. QGSP and a compatible terminal are required for graphical previews. AArch64 tested; x86_64 intended but not verified for this release.

```sh
git clone https://github.com/La-Farina/treeFM.git
cd treeFM
bash install.sh
treefm
```

## Controls

| Key | Action |
|---|---|
| j / k | Down / up |
| h | Parent |
| Enter | Select / deselect highlighted item for actions |
| d | Move selected item to Trash |
| D | Permanently delete selected item (press y to confirm) |
| l / Space | Toggle directory |
| ~ | Home |
| Backslash | Root |
| t | Trash |
| . | Hidden files |
| / | Search |
| n | Next match |
| q | Quit |

## Colors

Blue directories, white regular files, green executables/scripts, orange source code, purple images, pink GIFs/videos, yellow archives, cyan symlinks, gray hidden files and red Trash/errors.

Images retain native dimensions and may exceed the preview area. Video playback is not supported.

## Author

[La-Farina](https://github.com/La-Farina)
