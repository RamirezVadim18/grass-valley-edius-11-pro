<h1 align="center">Grass Valley Edius 11 Pro - Multicam Editing Suite on Windows 10/11</h1>

<p align="center"><i>Real-time multicam NLE with native mixed-format and mixed-frame-rate timeline support for news, sports and studio workflows. This page documents requirements, configuration paths, format handling, shortcuts, CLI flags and troubleshooting for editors and post-supervisors running Edius 11 Pro on Windows 10 or 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Grass Valley Edius 11 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ramirezvadim18.github.io/grass-valley-edius-11-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Edius 11 Pro is a 64-bit Windows NLE built around a background-render engine that keeps playback smooth while mixing codecs, resolutions and frame rates on a single timeline. The sections below cover deployment details an administrator or lead editor needs before rolling it out to a workstation fleet.

### What It Does

Cuts and assembles multicam sources in real time, converts between formats during playback, and exports masters or deliverables to broadcast-spec MXF, ProRes and H.264 targets. The engine offloads conversion to spare CPU cores and, where present, the GPU.

### Who It Is For

News editors working against same-day deadlines, sports productions pulling from multiple ISOs, and studio post teams that need one timeline to accept 1080i50, 2160p29.97 and 720p60 sources without a transcode pass. Workgroups with shared-storage projects benefit most.

### What Ships in the Build

The installer delivers the Edius editor, the AVCHD/HD/4K codec modules, the multicam bin, the background render service, and the Mync media browser. License activation hooks into the Grass Valley ID service; offline activation is available for air-gapped rooms.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (1909+) | Windows 11 64-bit (23H2+) |
| CPU | Intel Core i5 6th gen / AMD Ryzen 5 1600 | Intel Core i9 12th gen+ / AMD Ryzen 9 5900X+ |
| RAM | 16 GB | 32-64 GB for 4K multicam |
| GPU / Display | DirectX 12, 2 GB VRAM, 1920x1080 | 8 GB VRAM (RTX A2000 / RTX 4070 class), 2560x1440 |
| Storage | 512 GB SSD system + project drive | NVMe scratch array, 1 TB+ per active project |
| Timeline format mixing | Single format per sequence | Mixed 1080i/2160p/720p with frame-rate conversion enabled |

## Key Features

* **Real-Time Multicam** , synchronizes up to 16 angles by timecode or audio waveform and switches angles without pre-rendering.
* **Mixed-Format Timeline** , accepts SDR and HDR sources at different resolutions and frame rates in one sequence.
* **Background Rendering** , converts timeline segments asynchronously so playback keeps pace during edits.
* **Native Codec Support** , reads XAVC, XDCAM, AVCHD, ProRes, DNxHD/HR, R3D and BRAW through installed modules.
* **HDR Grading** , applies PQ and HLG looks with scopes and waveform monitoring on supported GPUs.
* **Export Presets** , writes AS-11, MXF OP1a, H.264 and ProRes deliverables with embedded timecode and caption tracks.
* **Workgroup Project Sharing** , locks bins and sequences across editors on shared storage to prevent collisions.
* **Proxy Mode** , generates and toggles low-res proxies for offline laptops, then conforms on the master machine.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Grass Valley\Edius\11.0\` | Per-user project list, layout, keyboard map and preference XML |
| `%LOCALAPPDATA%\Grass Valley\Edius\11.0\Cache\` | Render cache, waveform cache and thumbnail store |
| `%LOCALAPPDATA%\Grass Valley\Edius\11.0\Logs\` | Application, render-service and activation logs |
| `%PROGRAMDATA%\Grass Valley\Edius\11.0\Presets\` | Machine-wide export and sequence presets shared by all users |
| `%PROGRAMDATA%\Grass Valley\Edius\11.0\Plugins\` | Third-party import/export and effects modules |
| `%PROGRAMDATA%\Grass Valley\License\` | Local activation token and offline request files |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Keyboard map | Edius Default | Switch to Premiere or Avid mapping in Preferences > Keyboard |
| Background render | On (all segments) | Disable for air-tight GPU sync on weak laptops |
| Frame-rate conversion | Auto (blend) | Change to optical flow for 24p deliverables from 60p sources |
| Proxy generation | Manual | Enable auto-proxy for laptops on shared storage |
| Update channel | Stable | Opt into Beta for early format-module support |
| Telemetry / usage reporting | Opt-in | Toggle in Preferences > Privacy |
| Log verbosity | Info | Raise to Debug before filing support tickets |

## Format Comparison

| Timeline format | Typical use | Real-time layers (est.) | Render overhead | When to pick |
|-----------------|-------------|-------------------------|-----------------|--------------|
| 1080i50 XAVC | News, live sports | 6-8 streams | Low (2-4% CPU/stream) | Broadcast house standard, fastest turnaround |
| 2160p29.97 ProRes 422 | Studio, commercial | 3-4 streams | Medium (8-12% CPU/stream) | When master is UHD and delivery is ProRes |
| 720p60 AVCHD | ENG field capture, multicam | 10-12 streams | Low (<2% CPU/stream) | High-angle-count multicam at 60p |
| 2160p59.94 HDR HLG XAVC | HDR sport, event | 2-3 streams | High (15-20% CPU/stream) | HDR deliverables with GPU decode active |
| DNxHR SQ 1080p | Avid interop workgroup | 6-8 streams | Low (3-5% CPU/stream) | Handoff to Avid bays or round-trip workflows |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Play / pause timeline | Space |
| Set In point at playhead | I |
| Set Out point at playhead | O |
| Razor at playhead (selected track) | C |
| Multicam angle switch (next) | 1 through 9, or Shift+1..9 |
| Ripple delete selection | Shift+Delete |
| In / Out of loop playback | L |
| Add marker | M |
| Toggle proxy mode | Shift+P |
| Background render current sequence | Ctrl+R |
| Export timeline | Ctrl+E |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-project` | `<path.edp>` | Opens the specified project file at launch |
| `-render` | `<sequence-id>` | Queues the named sequence to the background render service |
| `-export` | `<preset>` | Exports the current timeline using the named preset |
| `-log` | `info\|debug\|trace` | Overrides log verbosity for the session |
| `-proxy` | `on\|off` | Forces proxy mode on regardless of stored preference |
| `-nogui` | (none) | Runs headless render service, used by scheduled jobs |
| `-reset-layout` | (none) | Resets the workspace layout to factory defaults |
| `-language` | `<lcid>` | Sets UI language, e.g. `1033` for en-US |

```bash
"C:\Program Files\Grass Valley\Edius 11\Edius.exe" -project "D:\Shows\EveningNews\evening_1900.edp" -render SEQ-MAIN -log info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success, project opened or job queued |
| 2 | Project file not found or corrupted |
| 3 | License validation failed |
| 4 | Render service unavailable |
| 5 | Export preset not installed |

## Troubleshooting

### Playback stutters on a mixed-rate timeline

Timeline plays back at wrong speed or drops frames when 60p sources sit next to 24p sources.
1. Confirm the sequence frame rate matches the dominant source, not an arbitrary value.
2. Set Frame-rate conversion to optical flow in Preferences > Playback.
3. Enable background render for the sequence and wait for the cache bar to fill.
4. Disable GPU decode if the driver build is older than the version listed on the Grass Valley support portal.
5. Move the project's cache folder to the fastest local NVMe if it lives on a spinning or network drive.

### Multicam angles drift out of sync after a cut

Audio waveform sync appears correct on import but angles slip a few frames mid-sequence.
1. Re-sync using timecode rather than waveform if the camera rigs recorded embedded TC.
2. Verify all sources share a single project frame rate in the source bin.
3. Check for variable-frame-rate capture (screen-recorded or phone footage) and convert to constant frame rate.
4. Rebuild the multicam bin from source, not from already-trimmed clips.

### Export to MXF fails at the AS-11 validation stage

Export completes but the deliverable is rejected by the QC tool with AS-11 errors.
1. Verify the export preset's target bitrate and GOP structure against the broadcaster spec sheet.
2. Ensure there is one timecode track only; remove any second TC source from the sequence.
3. Confirm captions are embedded, not sidecar, if the spec requires embedded.
4. Re-export with background render disabled, as a long background job can mask a stalled driver.

### Activation fails on a domain-joined workstation

Activation dialog returns "license service unreachable" on a locked-down machine.
1. Allow outbound HTTPS to the Grass Valley license host through the firewall.
2. Confirm the `%PROGRAMDATA%\Grass Valley\License\` folder is writable by the logged-in user.
3. Use offline activation file exchange if the seat is air-gapped.
4. Check that the system time is within 5 minutes of an NTP source; clock drift invalidates tokens.

## FAQ

### Can I edit 2160p59.94 multicam on a laptop without a discrete GPU?

Only with proxies enabled. With integrated graphics and 16 GB RAM, expect 2-3 concurrent 2160p streams at full resolution; the proxy mode is required for higher angle counts.

### Does Edius 11 Pro preserve HDR metadata when round-tripping through ProRes?

Yes, as long as the export preset is set to HLG or PQ and the source sequence carries the HDR metadata tag. Flat SDR sequences will strip the metadata regardless of target codec.

### How do workgroup projects avoid bin-lock collisions when two editors touch the same sequence?

Edius 11 uses advisory locks written to the shared storage folder. A second editor can open the sequence read-only, and the lock releases when the first editor closes the tab. Manual lock clearing is available in the workgroup settings panel.

## Notes

Edius, Grass Valley, and associated product names are trademarks of Grass Valley USA, LLC or its affiliates. Feature availability and default settings differ between Edius 11 Pro editions and build revisions; confirm details against the release notes shipped with your installation.