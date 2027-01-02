<p align="center">
  <img src="branding/lockup/formply3d-vault-lockup-light.svg" alt="FormPly3D Vault" width="420">
</p>

<h1 align="center">FormPly3D Vault</h1>

<p align="center">🇩🇪 <a href="README.md">Deutsch</a> | 🇬🇧 <b>English</b></p>

<p align="center"><a href="https://www.FormPly3D.de">www.FormPly3D.de</a></p>

<p align="center"><a href="https://www.buymeacoffee.com/RetroPeter"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me A Coffee" height="60" width="217"></a></p>

**FormPly3D Vault** is the library for your 3D printing files on Windows and the Mac. The Vault reads a
folder of STL, 3MF, OBJ, STEP, G-code and ZIP files, renders its own previews, sorts
everything into categories and sends models to your slicer or to
[FormPly3D](https://github.com/RetroPeter/FormPly3D) with one click. With
[FormPly3D Sync](https://github.com/RetroPeter/FormPly3D-Sync) the library stays the same on
every computer, end-to-end encrypted.

> Your files stay where they are. The Vault does not move or change any of your files. Tags,
> notes and favourites live in an index of their own. Only when several computers share the library
> does it create the hidden folder `.formply-vault` for them.

<p align="center">
  <img src="docs/img/screenshot.png" alt="FormPly3D Vault with tiles, categories and a 3D preview you can turn" width="900">
</p>

## Features

- **Its own previews:** the Vault renders STL, OBJ, 3MF and models inside ZIP files itself,
  without a graphics card, in the FormPly gradient. Multi-part models lie side by side as on
  the build plate, flat parts are shown from high above. In the background the Vault prepares
  the previews of all models, also while it looks through the library; after that every tile
  shows at once, from a NAS too. When a model changes, only its preview is made again
- **Local previews:** if you like, the Vault uses pictures from the model folder (JPG, PNG …)
  and the previews embedded in 3MF and G-code files. A cover can also be chosen by hand
- **3D view you can turn:** every model can be turned with the mouse in the preview, even
  large ones with millions of triangles
- **Two ways to sort:** **per folder** (a folder is one model, e.g. a figure made of several
  STLs) or **per file** (every file is a model, folders are categories). Single folders can
  be split into single models and joined again
- **Search and filter:** by name, tag, category, file name and note, plus categories as a
  tree, tags, formats and favourites. Sort by name, date, size or category. The category
  tree opens and closes like in Explorer (arrow or double click) and remembers what is open;
  the left bar can be dragged wider
- **Tags, notes, favourites:** for several models at once too (Ctrl+click, Shift+click,
  Ctrl+A)
- **Print data:** printer, material, nozzle, layer height, print time and filament from 3MF
  and G-code files
- **Send to the slicer:** a double-click or the button opens the model in the slicer. With
  several files you pick in a window which ones go. Anycubic Slicer Next, UltiMaker Cura,
  PrusaSlicer, OrcaSlicer, Bambu Studio, Creality Print and ELEGOO SatelLite are found by
  themselves; any other program can be chosen
- **Send to FormPly3D:** STEP, IGES, STL, 3MF, OBJ, glTF and `.formply` open straight in
  FormPly3D
- **Delete a model:** The bin next to "Show in Explorer" moves all files of a model to the
  recycle bin (on a network drive: deletes them for good, after a clear question)
- **Find duplicates:** 3D and print files with the same content, biggest first. The search
  only runs when you ask (**"Start scan"** under "Duplicates"), in the background. Content
  counts, not the name: possible duplicates are read in full and compared byte by byte; only
  checked groups are shown. The result is kept with the time of the search, also after a
  restart; if the library has changed since, the Vault says so. Next to each copy, **"Model"**
  shows the model it belongs to on the right, with preview and all files, so you see where a
  copy is still needed. Tick the extra copies and move them to the recycle bin (on a network
  drive: delete them); one file of each group always stays. What is kept several times on purpose is hidden with **"Intentionally twice"**,
  on the other computers too. With a library on a NAS the other computers take the result over instead of
  reading everything again
- **Library on a NAS:** When the library lies on a network drive, under
  `\\server\share` or, on the Mac, on a share mounted under `/Volumes`, every computer opens
  the same folder. Tags, notes and the rest are shared
  automatically, without a sync server (see [Sync](#sync)). NAS system folders such as
  `@eaDir`, `#recycle` and `#snapshot` are skipped
- **Fast reading with progress:** Big files are only sampled (start, end, middle), so even a
  big library on a NAS is read much faster. What the Vault is doing shows as numbers and a
  bar. If a folder cannot be reached for a while, its models keep their tags and notes in the
  index. The Vault looks for new files at the start, after
  that only when asked: **F5** or "Read again" in the menu. So the previews are made in peace,
  without interruption
- **Sync:** through FormPly3D Sync with the same accounts and the same encryption as
  FormPly3D, in a channel of its own (see [Sync](#sync))
- **German and English**, switchable in the settings
- **Light or dark:** the look follows the system or stays light or dark, switchable in the
  settings

## Install

[Releases](https://github.com/RetroPeter/FormPly3D-Vault/releases) has
`FormPly3D-Vault-Setup-<version>.exe`. The setup installs for all users to
`C:\Program Files\FormPly3D Vault` (Windows asks for administrator rights) and adds a Start
menu entry and, if you like, a desktop shortcut. Uninstall as usual in the Windows settings.

Requires Windows 10 or 11, 64-bit. To update, install the new version over the old one;
library and settings stay.

**Mac:** Releases has `FormPly3D-Vault-<version>-macOS.dmg` (Apple chip and Intel, macOS 11 and
later). Open the DMG and drag FormPly3D Vault to Applications. On the first start macOS asks,
because the app is not notarised by Apple: right-click the app › Open.

## First steps

1. On the first start, choose the **library folder**, the folder with your 3D printing files
2. Choose whether **a folder is one model** or **every file counts on its own**. This can be
   changed later in the settings
3. The Vault reads the folder and makes the previews. For big libraries this takes a while
   the first time; after that it only reads what is new or changed

New files in the folder are read at the start, in between with **F5**.

## Sync

The Vault syncs its library through
[FormPly3D Sync](https://github.com/RetroPeter/FormPly3D-Sync), version **1.0 or later**. It
uses the same accounts and the same sync passphrase as FormPly3D, but a **channel** of its
own (`vault`): FormPly3D sees no Vault files and the other way round.

1. Click the **cloud** at the top right
2. Enter the server address, user, password and a device name
3. Compare the **fingerprint** of the server certificate with the server's status page and
   trust it
4. Enter the **sync passphrase**, the same as in FormPly3D

The whole library is synced, with pictures, instructions and ZIP files. Deleted files stay
in the server's trash for 60 days, and the last three versions of every file are kept. Files
above the server's size limit (1024 MB by default) are skipped and named in the log. The dot
on the cloud shows the state: green up to date, orange syncing, red error.

Tags, notes, favourites, covers and split folders go along: every computer writes its changes to a
file of its own under `.formply-vault/meta` in the library, and the sync brings them to the
others. For each model the newest change wins.

### Library on a network drive

When the library lies on a NAS (a network drive such as `Z:` or a path like
`\\DISKSTATION\Data\3D printing`), the Vault uploads **no files** to the sync server: they
already lie in one place, and every computer opens the same folder. Only tags, notes, favourites,
covers, split folders and the result of the duplicate search are shared between the computers,
through the same `.formply-vault/meta` folder. No sync server is needed for that.

**Signing in to the sync server** is optional here. In the sync window, sign in with server,
user, password and sync passphrase:

- The Vault checks account and sync passphrase and shows as a device in the server's web
  interface.
- Tags, notes and the other details in `.formply-vault/meta` are **encrypted** with the sync
  passphrase. A Vault that is not signed in can then neither read nor change them; every computer
  needs the same passphrase.
- **Only this metadata is encrypted.** The files on the NAS stay as they are and readable by
  anyone with access to the share. Who may access it is set on the NAS (share permissions).
- Without the sync passphrase, encrypted tags and notes cannot be recovered. The files
  themselves are not affected.

If the server cannot be reached, the Vault still unlocks the metadata with the kept
passphrase. If Vault files from an earlier sync are still on the server, the sync window says
so; they can be removed in the server's web interface with **"Empty Vault data"**.

## Settings

| Setting | Meaning |
|---|---|
| **Sprache / Language** | German or English |
| **Library** | the folder with your 3D printing files |
| **Models** | per folder or per file |
| **Tile size** | small, medium or large |
| **Slicer** | automatically the first one found, or a program of your choice |
| **FormPly3D** | found by itself, otherwise choose it here |
| **Use local previews** | on: pictures from the folder and embedded previews; off: render everything |
| **Previews** | make all again |

## Keyboard shortcuts

| Key | What |
|---|---|
| Ctrl+F | Search |
| F5 | Read the library again |
| Esc | Clear the selection, close the preview |
| Ctrl+A | Select all models |
| Ctrl+click, Shift+click | Select several models, a range |
| Double-click | Open in the slicer |
| Right-click | The model's menu |
| F1 | Overview of the shortcuts |

## Formats

| Format | Recognised | Own preview | To slicer | To FormPly3D |
|---|---|---|---|---|
| STL, OBJ | ✓ | ✓ | ✓ | ✓ |
| 3MF | ✓ | ✓, embedded picture too | ✓ | ✓ |
| ZIP with models | ✓ | ✓ (models in the archive) | | |
| STEP, IGES | ✓ | | ✓ | ✓ |
| glTF | ✓ | | | ✓ |
| AMF, PLY | ✓ | | ✓ | |
| `.formply` | ✓ | turnable (once saved with FormPly3D 1.0.8 or later), else the picture in the file | | ✓ |
| G-code, BGCode | ✓ | embedded picture | ✓ | |
| Pictures, PDF, text | as part of the model | as cover | | |

## Where the data lives

| What | Where |
|---|---|
| Settings, sync sign-in | `%APPDATA%\FormPly3D Vault` (Mac: `~/Library/Application Support/FormPly3D Vault`) |
| Index (tags, notes, favourites), previews, `absturz.log`, `langsam.log` (steps that hold the window up for more than 0.1 s) | `%LOCALAPPDATA%\FormPly3D Vault` (Mac: `~/Library/Caches/FormPly3D Vault`) |
| Sync state of the library | folder `.formply-sync` in the library folder |
| Shared tags, notes etc. (NAS or sync) | folder `.formply-vault/meta` in the library folder, one file per computer |
| Sync credentials | Windows Credential Manager or the Mac keychain ("FormPly 3D Sync") |

You can delete the index; the Vault builds it again. Only tags, notes, favourites and covers
are lost then, unless the library is shared (NAS or sync): then it gets them back from
`.formply-vault/meta`.

## Build it yourself

Rust as in [`rust-toolchain.toml`](rust-toolchain.toml):

```bash
git clone https://github.com/RetroPeter/FormPly3D-Vault.git && cd FormPly3D-Vault
cargo test --workspace
cargo run --release -p formply3d-vault
```

For Windows on Linux (MinGW and NSIS): `scripts/build-windows.sh` builds
`FormPly3D-Vault.exe` and the setup into `dist/windows`. On Windows use
`TARGET=x86_64-pc-windows-msvc ./scripts/build-windows.sh` (Git Bash).

On the Mac, `scripts/build-macos.sh` builds FormPly3D Vault.app and the DMG into `dist/macos`
(Xcode or the Command Line Tools are needed).

On GitHub, **Actions › FormPly3D Vault Windows › Run workflow** runs the tests and builds the exe,
**Actions › FormPly3D Vault Mac › Run workflow** the DMG; the result is then a download on that run.

## Project layout

```
apps/vault            the Windows app (interface, background work, sync window)
crates/vault-core     reading, file kinds, index (SQLite), tags, duplicates, 3MF/G-code data
crates/vault-render   mesh loading (STL, OBJ, 3MF, ZIP) and the software renderer for previews
branding/             logo, icons, lockups
packaging/windows     setup (NSIS)
scripts/              build scripts
```

FormPly3D and FormPly3D Vault share the sync client (encryption, sync API, folder sync): Cargo
fetches it from [`FormPly3D-Sync/rust/formply-sync`](https://github.com/RetroPeter/FormPly3D-Sync/tree/main/rust/formply-sync) when building.

## Intended use

FormPly3D Vault is a free, non-commercial open-source tool for managing, searching and
previewing 3D printing files. It does not change models and does not judge whether a model is
fit for a purpose. Whoever prints checks dimensions, scale and a closed mesh in the slicer. The
full notes are in the app under “About”. Please report problems in the
[issues](https://github.com/RetroPeter/FormPly3D-Vault/issues).

## Support

FormPly3D, FormPly3D Sync and FormPly3D Vault are free of charge and free. If you would like
to support the project, I am happy about a coffee.

<p align="center"><a href="https://www.buymeacoffee.com/RetroPeter"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me A Coffee" height="60" width="217"></a></p>

## License

© 2026 Peter Schäfer (RetroPeter) · [www.FormPly3D.de](https://www.FormPly3D.de) · [www.RetroPeter.de](https://www.RetroPeter.de)

FormPly3D Vault is free software under the
[GNU Affero General Public License v3.0 or later](LICENSE) (AGPL-3.0-or-later).

**Name and logo** "FormPly3D", "FormPly3D Sync", "FormPly3D Vault" and the FormPly logo are
excluded (AGPL-3.0, section 7 c and e): anyone who passes FormPly3D Vault on must use a name and logo
of their own and must not present their version as the original. Official versions are
published only by the author. Details are in [`NOTICE.md`](NOTICE.md).

The free components it uses and their licenses are listed in
[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
