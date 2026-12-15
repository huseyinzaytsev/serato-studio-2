<h1 align="center">Serato Studio 2 - Beat Making and Music Production for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat" alt="Version 2026"></p>

<p align="center"><i>Serato Studio 2 - beat making software, drum machine sequencing, stem separation, MIDI recording</i></p>

<p align="center"><img src="./assets/cover.png" alt="Serato Studio 2 on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://huseyinzaytsev.github.io/serato-studio-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-pad choke groups in the Drum Machine, configurable from the pad context menu.
* Fixed an audio dropout that occurred when switching sample rates while a stem separation job was running in the background.
* Improved stem separation speed on CPU-only systems by roughly 20 percent for four-stem exports.
* Removed the legacy FX rack preset format and added automatic conversion to the new preset container on first open.
* Updated the bundled MIDI driver to resolve stuck notes when controllers were hot-plugged during playback.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | Pad choke groups, faster CPU stem separation, MIDI driver update |
| 2026.2 | 2026-01-14 | Stem separation queue, WAV and FLAC export fixes, preset browser search |
| 2025.6 | 2025-11-25 | MIDI capture on the sequencer, FX rack preset format conversion |
| 2025.5 | 2025-10-08 | Audio recording latency compensation, project autosave interval setting |
| 2025.4 | 2025-09-02 | Drum Machine pad labels, mixer channel strip layout refresh |

## Core features

* Sequence drums on a 16-pad drum machine with per-pad level, pan, and tuning controls.
* Record audio and MIDI into the timeline with loop recording and take comping.
* Separate imported tracks into stems and route each stem to its own mixer channel.
* Load WAV, AIFF, MP3, and FLAC files into the sample and clip browser.
* Sync project tempo to imported loops with automatic beat grid detection.
* Map MIDI controllers through the built-in MIDI mapping editor.
* Export finished projects to WAV, FLAC, and MP3 at selectable bit depths.
* Save projects as .studio files with versioned project format support.

## Migration from previous versions

Projects saved in the previous major version open in Serato Studio 2 and are upgraded on first save; the old project file is left untouched on disk. The FX rack preset format changed, so legacy presets are converted automatically when a project referencing them is opened. The settings directory moved from the older per-user folder to `%APPDATA%\Serato\Studio2`, and the legacy location is read once on first launch.
​
Before upgrading, copy your project folder and the old settings directory to a backup location. After installing Serato Studio 2, launch it once so the first-run migration imports your controller mappings and recent project list, then confirm the mapping list under Settings, MIDI before opening older projects. If you keep both versions installed, open upgraded projects only in Serato Studio 2.

## FAQ

### Can I run stem separation offline without a network connection?

Yes. Stem separation runs locally on CPU or GPU. The first run downloads the separation model once, after which all jobs process offline from the separation queue.

### What happens to my controller mappings after the upgrade?

Mappings are imported from the legacy settings folder during first-run migration. Mappings that referenced removed FX parameters are listed in the mapping editor with a warning and must be reassigned.

### Does the drum machine support odd time signatures?

Yes. The sequencer grid accepts step counts other than 16, and per-pad choke groups work independently of the grid length.

### Can I open the same project in both the previous version and Serato Studio 2?

A project saved in Serato Studio 2 cannot be opened by the previous version because of the project format change. Keep separate copies if you need to work in both.

## Notes

Serato and Serato Studio are trademarks of Serato Audio Research Ltd. This page describes release history for Serato Studio 2 on Windows 10 and 11. Product names and file formats referenced belong to their respective owners.

<!-- m:b9f7205afb -->

