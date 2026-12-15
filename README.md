<h1 align="center">Bandicut Pro - Lossless Video Cutting and Joining on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Bandicut Pro - video cutter, lossless trimmer, clip joiner, batch cut</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bandicut Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup Assistant</h2>

<p align="center">
  <a href="https://wbansal94.github.io/bandicut-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added hardware-accelerated H.265 encoding on the Join tab for clips recorded at 4K and above.
* Fixed a bug where splitting an MP4 at a keyframe boundary could leave the wrong frame on the first segment.
* Improved batch cut throughput by roughly 20 percent on multi-track input by reusing the decode pipeline between jobs.
* Added an option in Settings > Output to keep the original file timestamps on extracted segments.
* Removed the legacy DirectShow fallback decoder, so preview now relies only on the bundled bundled decoder.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 15.7.0 | 2026-02-18 | HEVC join encoding, keyframe split fix, batch speedup |
| 15.6.2 | 2026-01-27 | MOV timecode fix, preview scrubbing, settings export |
| 15.6.1 | 2025-12-09 | MKV audio sync fix, faster segment seek |
| 15.5.0 | 2025-10-21 | Multi-select cut list, subtitle stream passthrough |
| 15.4.1 | 2025-09-03 | AV1 detection, crash fix on long recordings |

## Core features

* Extract segments from a video without re-encoding, keeping the original bitstream and quality.
* Join multiple clips on the Join tab with matching codec, resolution, and frame rate checks.
* Process a folder of recordings in one batch run, applying the same cut points to each file.
* Preview and scrub the timeline before cutting, with frame-accurate seek on commonly used containers.
* Carry audio and subtitle streams through cuts without conversion.
* Detect the codec of the source file and warn before a cut would require re-encoding.
* Export the cut list as a separate file so the same segments can be reused later.

## Migration from previous versions

Version 15.7.0 drops the legacy DirectShow decoder used for preview in the 15.0 to 15.3 series, so older codec packs installed for preview playback are no longer read. Saved cut lists from 15.0 and later load without conversion; project files written before 14.5 need to be reopened and re-saved once. Settings that lived in the Windows registry under the previous key were moved to the per-user settings file.

Before upgrading, open Settings > General and use Export settings to write a backup file, then quit any running Bandicut Pro process. Run the 15.7.0 installer over the existing installation, which keeps your output presets, and use Import settings on first launch if you restored the machine or moved to a new Windows profile.

## FAQ

### Does a lossless cut still work if my source file starts mid-GOP?

Yes, but the first segment may begin at the nearest keyframe rather than the exact frame you selected. Bandicut Pro marks those cut points in the timeline so you can see where the keyframe falls before exporting.
​
### Can I join clips that were recorded with different codecs?

No. The Join tab requires matching codec, resolution, and frame rate, and it reports the mismatch before starting. Re-encode one of the clips first, or cut them separately and join the resulting segments.

### Where does Bandicut Pro write its temporary files during a batch run?

Temporary data goes to the folder set in Settings > General, which defaults to the system temp directory. Point it at another drive if you are cutting long recordings and the system drive is close to full.
​
### Does cutting a clip change its metadata?

Container-level metadata such as creation date, comment, and GPS blocks is copied to each segment when the format supports it. The option to keep original file timestamps on extracted segments is available in Settings > Output.
​
## Notes

Bandicut Pro is developed by Bandicam Company. Windows is a trademark of Microsoft Corporation. Other codec and container names are property of their respective owners.

<!-- m:af0fd161aa -->
