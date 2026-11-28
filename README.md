<h1 align="center">Winzip 29 Pro - Archive Compression and Encryption Suite for Windows 10/11</h1>

<p align="center"><i>Winzip 29 Pro is a desktop archiving tool for IT admins, power users, and office teams who compress, extract, and password-protect files on Windows 10 and 11. This page documents requirements, configuration paths, CLI flags, keyboard shortcuts, and known failure modes for the Winzip 29 Pro build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-23a5d5?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Winzip 29 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sdkwestsmall07.github.io/winzip-29-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Winzip 29 Pro is the paid desktop edition of the Winzip archiver, targeting users who need AES encryption, split archives, and Cloud-link handoff rather than the basic Zip shell extension.

### What It Does

Compresses files and folders into ZIP, ZIPX, 7Z, LHA, and TAR archives, extracts downloaded bundles, applies AES-256 password protection, and wraps archives for delivery through email or cloud destinations. Split-volume output is supported for sizes above single-message limits.

### Who It Is For

IT administrators staging software payloads, office teams sharing password-protected folders, and power users who routinely extract multi-part downloads. The Pro tier adds batch conversion, command-line automation, and backup jobs that the standard edition omits.

### What Ships in the Build

The installer bundles the Winzip GUI (`winzip32.exe`), the command-line helper (`wzzip.exe` / `wzunzip.exe`), the shell integration DLL, the Cloud-link provider set, and the job scheduler service. A separate MSI is provided for silent deployment via Group Policy.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later (x64) |
| CPU | 1.0 GHz dual-core | 2.5 GHz quad-core or better |
| RAM | 2 GB | 8 GB |
| Display | 1024 x 768, 100% scaling | 1920 x 1080, 125% scaling |
| Storage | 350 MB free for install | 2 GB free plus archive workspace |
| Archive engine | 32-bit zip path | 64-bit ZIPX + AES-256 path |

## Key Features

* **AES-256 Encryption** , applies password protection with AES-256 to ZIP and ZIPX archives before sharing.
* **Split Archive Output** , divides large bundles into fixed-size volumes for email attachment limits.
* **Batch Conversion** , converts folders of legacy archives to ZIPX in one queued job.
* **Cloud-Link Handoff** , uploads an archive to a linked provider and writes a share URL into the clipboard.
* **Command-Line Helper** , drives compress and extract operations from scripts via `wzzip.exe` and `wzunzip.exe`.
* **Scheduled Backup Jobs** , runs archive-and-encrypt jobs on a user-defined interval through the scheduler service.
* **Shell Context Menu** , exposes extract, compress, and encrypt actions from Explorer right-click.
* **Integrity Verification** , runs a CRC check over archive contents and reports corrupt members by name.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\Nico\Winzip\winzip.ini` | Per-user GUI preferences, last paths, and toolbar layout |
| `%APPDATA%\Nico\Winzip\jobs\` | Saved backup and batch conversion job definitions |
| `%LOCALAPPDATA%\Nico\Winzip\Cache\` | Temporary extraction workspace and thumbnail cache |
| `%LOCALAPPDATA%\Nico\Winzip\Logs\` | Per-session operation and error logs |
| `%PROGRAMDATA%\Nico\Winzip\Config\` | Machine-wide defaults pushed by administrator policy |
| `%PROGRAMDATA%\Nico\Winzip\CloudProviders\` | Registered Cloud-link provider manifests |

| Setting | Default | Notes |
| --- | --- | --- |
| Default archive format | ZIPX | Change to ZIP for maximum external compatibility |
| Compression level | Normal | Options: None, Super fast, Fast, Normal, Maximum |
| Encryption method | AES-256 | Falls back to Zip 2.0 only if the target tool needs it |
| Update channel | Stable | Switch to Beta for pre-release builds |
| Log level | Info | Raise to Debug for support tickets |
| Telemetry | Enabled | Toggle off in Settings, Privacy |
| Shell context menu | Enabled | Disable to reduce Explorer load on low-end machines |

## Format Comparison

| Format | Compression ratio | AES-256 support | Multi-volume | Best for |
| --- | --- | --- | --- | --- |
| ZIP | Baseline | Yes (Winzip extension) | Yes | Broadest recipient compatibility |
| ZIPX | 15 to 40% smaller than ZIP | Yes | Yes | Internal sharing, smaller payloads |
| 7Z | 20 to 50% smaller than ZIP | Yes | Yes | Large source trees and installers |
| TAR | None (container) | No | No | Unix handoff and pipeline staging |
| LHA | Low | No | Yes | Legacy Japanese-locale archives |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New archive | `Ctrl+N` |
| Open archive | `Ctrl+O` |
| Add files to archive | `Insert` |
| Extract to folder | `Ctrl+E` |
| Extract to current folder | `Shift+E` |
| Test archive integrity | `Ctrl+T` |
| Encrypt archive | `Ctrl+Shift+P` |
| Toggle flat view | `Ctrl+F` |
| Refresh archive view | `F5` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `-a` | archive path | Create or append to an archive |
| `-e` | extract folder | Extract archive contents to a target directory |
| `-s` | `AES256` | Set the encryption cipher for the output archive |
| `-p` | password string | Supply the archive password non-interactively |
| `-r` | none | Recurse into subdirectories when adding files |
| `-x` | pattern | Exclude files matching the given wildcard |
| `-v` | size in bytes | Split output into volumes at the given size |
| `-t` | none | Test archive integrity after writing |

```bash
wzzip -a -r -s AES256 -p "S3cret" -v 20971520 C:\out\payload.zip C:\src\bundle\*
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Success, no warnings |
| 1 | Completed with non-fatal warnings |
| 2 | Archive or password error |
| 3 | Path or permission failure |
| 4 | User cancelled via prompt |

## Troubleshooting

### Explorer context menu missing after update

Right-click entries disappear after an in-place upgrade because the shell extension DLL is not re-registered.

1. Close all Explorer windows and open Task Manager.
2. End the `explorer.exe` process tree.
3. Run `regsvr32 "%PROGRAMFILES%\Nico\Winzip\wzshlext.dll"` from an elevated prompt.
4. Restart `explorer.exe` and confirm the menu entry returns.

### AES-256 archive rejected by recipient

External tools report the archive as corrupt when AES-256 is enabled against older recipients.

1. Reopen the archive and choose Extract, then repackage via New Archive.
2. Set encryption to Zip 2.0 legacy in the encryption dialog if the recipient uses Windows built-in Zip.
3. Alternatively, keep AES-256 and instruct the recipient to open with 7-Zip 19 or later.
4. Verify with `-t` before delivery.

### Split volumes fail to extract

Multi-volume archives extract partially when one volume is missing or renamed.

1. Confirm all volumes share the same base name and suffix sequence.
2. Place all volumes in the same folder before extraction.
3. Re-extract starting from the `.zip` (first) volume only, not a later part.
4. Run the integrity test flag `-t` to identify the missing member.

### Scheduled backup job never fires

Backup jobs stay in "Pending" state after the scheduler service is stopped or the machine sleeps.

1. Open Services and confirm the `Winzip Job Scheduler` service is Running and set to Automatic.
2. Check the trigger under Settings, Jobs for a "wake to run" flag.
3. Review `%LOCALAPPDATA%\Nico\Winzip\Logs\job.log` for a permission error on the destination path.
4. Re-save the job to refresh the task registration in Task Scheduler.

## FAQ

### Why does ZIPX produce a smaller output than ZIP for the same folder?

ZIPX selects the best compressor per file (bzip2, LZMA, or PPMd) rather than fixed DEFLATE, so text-heavy trees shrink further at the cost of slower extraction on non-Winzip tools.

### Can I deploy Winzip 29 Pro silently across a domain?

Yes. The bundled MSI accepts `/qn` for silent install and a `LICENSEKEY` public property, so the license can be pushed via Group Policy or Intune without a first-run prompt.

### Does the command-line helper require the GUI to be running?

No. `wzzip.exe` and `wzunzip.exe` operate standalone from scripts, though the license file must already be present under `%PROGRAMDATA%\Nico\Winzip\Config\` for the Pro features to unlock.

## Notes

Winzip and the Winzip logo are trademarks of Corel Corporation and its affiliates. This page documents behavior of Winzip 29 Pro on Windows 10 and 11 only; features and paths may differ in other editions or build numbers.