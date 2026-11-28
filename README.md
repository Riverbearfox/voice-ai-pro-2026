<h1 align="center">Voice AI Pro 2026 - Voice Cloning and Text-to-Speech Studio on Windows 10/11</h1>

<p align="center"><i>Voice AI Pro 2026 is a Windows voice cloning and speech synthesis tool used by audiobook producers, video editors, and localization teams. This page documents build requirements, engine options, configuration paths, CLI flags, and known fixes for the 2026 release.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Voice AI Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://riverbearfox.github.io/voice-ai-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Voice AI Pro 2026 converts text into speech and builds reusable voice profiles from short reference recordings. Rendering runs locally on GPU or CPU, with optional cloud fallback for low-spec machines.

### What It Does

The app ingests text (paste, TXT, SRT, or EPUB), applies a cloned or preset voice profile, and exports WAV or MP3 with adjustable pacing, pitch, and emphasis. Batch jobs process entire folders and preserve SRT timing offsets.

### Who It Is For

Video editors dubbing narration, audiobook producers generating long-form chapters, and localization teams producing multilingual variants of one script. Power users drive the same engine through `voicepro-cli.exe` for scripted pipelines.

### What Ships in the Build

The installer bundles the runtime, two local neural engines (Standard and HQ), six preset voices, a sample voice profile, and the CLI helper. Cloud engine access requires account sign-in and is metered separately.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, SSE4.2 | 8 cores or higher |
| RAM | 8 GB | 16 GB |
| GPU / display | DirectX 11, 2 GB VRAM | DirectX 12, 8 GB VRAM (RTX 20-series or newer) |
| Storage | 4 GB free | 20 GB free, SSD |
| Voice profile capture | 30 seconds clean mono audio | 3 minutes at 48 kHz, low room noise |

## Key Features

* **Voice Cloning** , builds a speaker profile from 30 seconds to 3 minutes of reference audio and stores it as a `.vprofile` file.
* **Batch Narration** , renders TXT, SRT, or EPUB input to timed WAV or MP3 in a single queue.
* **Pacing and Emphasis Control** , adjusts words-per-minute, sentence pauses, and per-phrase stress without re-recording.
* **Multilingual Output** , produces the same script in up to 24 languages while retaining the cloned timbre.
* **Timeline Sync** , aligns narration to SRT cues and writes an updated subtitle file alongside the audio.
* **Hardware Offload** , selects GPU, CPU, or hybrid execution per job based on available VRAM.
* **CLI Automation** , exposes the full render pipeline to `voicepro-cli.exe` for scheduled or CI-driven jobs.
* **Project Archive** , packages script, profile, and settings into a portable `.vproj` bundle.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\VoiceAIPro2026\config.json` | Primary application settings and engine selection |
| `%LOCALAPPDATA%\VoiceAIPro2026\profiles\` | Cloned and preset voice profiles (`.vprofile`) |
| `%APPDATA%\VoiceAIPro2026\projects\` | Saved `.vproj` bundles and render queues |
| `%APPDATA%\VoiceAIPro2026\logs\` | Rotating render and diagnostic logs |
| `%PROGRAMDATA%\VoiceAIPro2026\models\` | Shared neural engine weights (Standard, HQ) |
| `%PROGRAMDATA%\VoiceAIPro2026\licenses\` | Machine-bound license cache and activation tokens |

| Setting | Default | Notes |
|---------|---------|-------|
| `engine.default` | `standard` | Switch to `hq` for higher fidelity at roughly 2x render time |
| `render.outputFormat` | `wav` | Also accepts `mp3` and `flac` |
| `render.sampleRate` | `48000` | 22050, 44100, or 48000 Hz |
| `ui.hotkey.capture` | `Ctrl+Shift+R` | Global hotkey to start a render of the active script |
| `update.channel` | `stable` | `stable`, `beta`, or `pinned` |
| `telemetry.enabled` | `false` | Sends anonymous render stats; no text or audio leaves the machine when off |
| `log.level` | `info` | `debug`, `info`, `warn`, or `error` |

## Engine Comparison

| Engine | Avg render speed (RTF) | VRAM use | Languages | When to pick |
|--------|------------------------|----------|-----------|--------------|
| Standard (CPU) | 0.35x realtime | 0 GB | 12 | Short clips, machines without a discrete GPU |
| Standard (GPU) | 2.8x realtime | 3 GB | 12 | Default for most desktop renders |
| HQ (GPU) | 1.2x realtime | 7 GB | 24 | Audiobooks and deliverables needing natural prosody |
| Cloud | 6.0x realtime (network bound) | 0 GB | 24 | Low-spec laptops or one-off jobs under a metered plan |

RTF = realtime factor, measured on a 10-minute script at 48 kHz. Cloud throughput depends on upload speed.

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Import script | `Ctrl+I` |
| Start render of active script | `Ctrl+Shift+R` |
| Toggle render queue panel | `Ctrl+Q` |
| Capture a new voice profile | `Ctrl+Shift+V` |
| Copy selected clip to clipboard | `Ctrl+Shift+C` |
| Open Settings | `Ctrl+,` |
| Open log folder | `Ctrl+Shift+L` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | path | Path to TXT, SRT, or EPUB source file |
| `--profile` | name or path | Voice profile to apply (preset name or `.vprofile` path) |
| `--engine` | `standard` \| `hq` \| `cloud` | Selects the render engine |
| `--output` | path | Destination file or folder for rendered audio |
| `--format` | `wav` \| `mp3` \| `flac` | Output container and codec |
| `--lang` | BCP-47 code | Target language for multilingual render |
| `--speed` | 0.5 to 2.0 | Pacing multiplier relative to the profile default |
| `--batch` | folder | Renders every supported file in the folder as one queue |

```bash
voicepro-cli.exe --input chapter01.txt --profile narrator_01.vprofile --engine hq --output out\ --format mp3 --lang en-US
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully |
| 10 | Invalid input or unsupported source format |
| 20 | Voice profile missing or corrupted |
| 30 | Engine initialization failed (GPU/driver or model weights) |
| 40 | Output path unwritable or disk full |

## Troubleshooting

### Render stalls at "Initializing HQ engine"
Happens when the HQ weights are not present or the GPU falls below the 7 GB VRAM threshold.

1. Open Settings, then Engines, and confirm HQ is listed as installed; run the model repair if not.
2. Close other GPU-using apps (browser hardware acceleration, games, or OBS).
3. Lower `render.sampleRate` to 44100 or switch engine to `standard` as a temporary workaround.

### Cloned voice sounds metallic or robotic
Typically caused by reference audio with background noise, clipping, or short duration.

1. Re-capture the profile with 60 to 180 seconds of clean, quiet-room speech.
2. Verify the reference peak stays below -6 dBFS and has no hum or room echo.
3. In the profile editor, run the cleanup pass and re-save as a new `.vprofile`.

### Batch job skips files silently
The batch runner skips unsupported extensions without failing the whole queue.

1. Check the queue log at `%APPDATA%\VoiceAIPro2026\logs\batch.log`.
2. Confirm each file is UTF-8 encoded; ANSI text may render as garbage or be skipped.
3. Re-run with `--log-level debug` to see per-file skip reasons.

### Multilingual output reverts to English
Happens when `--lang` is set but the active profile has no matching phoneme map.

1. Verify the selected profile supports the target language in the profile editor.
2. Re-capture the profile with a passage in the target language, or switch to a preset.
3. Confirm `--lang` is a valid BCP-47 code (for example `es-ES`, not `Spanish`).

## FAQ

### Can I use one voice profile across multiple projects?
Yes. Profiles are stored independently of projects under `%LOCALAPPDATA%\VoiceAIPro2026\profiles\` and can be shared or copied between machines, provided the target machine's license permits it.

### Does the CLI respect the GUI's active project settings?
The CLI reads `config.json` and the selected profile at invocation time. Pass `--engine`, `--profile`, and `--format` explicitly if you need a job that ignores current GUI settings.

### How long does HQ rendering take for a 60-minute audiobook chapter?
At HQ engine on a recommended GPU, expect roughly 50 minutes of render for a 60-minute chapter (about 1.2x realtime). Rendering time doubles on Standard CPU and drops to about 12 minutes on the Cloud engine.

## Notes

Voice AI Pro 2026 is an independent product. Windows, DirectX, and related marks are property of Microsoft Corporation. Voice cloning should only be used with recordings you have rights to; the license agreement prohibits impersonation of public figures.