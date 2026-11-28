<h1 align="center">Pixelmator Pro Windows - Layer-Based Raster Editor for Windows 10/11</h1>

<p align="center"><i>Pixelmator Pro Windows is a layer-based photo editor for Windows 10/11 that handles retouching, color grading, AI cutouts, and print-ready export. This page documents requirements, configuration paths, shortcuts, CLI flags, and fixes for support admins and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Pixelmator Pro Windows on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://commitblack.github.io/pixelmator-pro-windows/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Pixelmator Pro Windows combines non-destructive layer editing with GPU-accelerated color pipelines and on-device machine learning for subject selection. The sections below describe the desktop build only, not any mobile or web companion.

### What It Does

Loads PSD, PNG, TIFF, and HEIC files into a layered canvas where brushes, adjustment layers, and vector masks stack non-destructively. The ML engine produces cutouts and auto color corrections that stay editable as layer masks.

### Who It Is For

Photographers preparing social exports, print production staff cleaning up CMYK artwork, and admins who script batch conversions for shared project folders. Comfort with layer stacks and color profiles is assumed.

### What Ships in the Build

The installer drops the main editor binary, a headless exporter named `ppro.exe`, the ML model pack, and a set of ICC profiles. A start menu shortcut registers the `pixelmator-pro://` URI handler for deep links.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (build 19044) | Windows 11 23H2 |
| CPU | Dual-core x64, SSE4.2 | 8-core x64 with AVX2 |
| RAM | 8 GB | 32 GB |
| GPU or display | DX11 GPU, 1280x800 | DX12 GPU with 6 GB VRAM, 1920x1080 or higher |
| Storage | 4 GB SSD space | 20 GB NVMe for scratch and model cache |
| Color management | sRGB display profile | Calibrated wide-gamut monitor with ICC v4 profile |

## Key Features

* **Non-destructive layer stack** , keeps every adjustment, mask, and brush stroke editable after a save.
* **ML subject cutout** , isolates people and objects into a masked layer without manual tracing.
* **Color adjustment layers** , applies curves, levels, and selective color on their own layers.
* **Retouch brushes** , heals, clones, and repairs blemishes with GPU-accelerated strokes.
* **RAW and HEIC import** , decodes camera files and iPhone captures for editing.
* **Export presets** , writes PNG, JPEG, TIFF, and PSD with embedded ICC profiles.
* **Batch export** , converts whole folders through the headless `ppro.exe` binary.
* **ML upscale** , enlarges raster layers with a trained model instead of bicubic stretching.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\PixelmatorPro\Preferences.plist` | User preferences: theme, autosave interval, units |
| `%LOCALAPPDATA%\PixelmatorPro\Caches\` | Thumbnail and document preview cache |
| `%LOCALAPPDATA%\PixelmatorPro\Models\` | Downloaded ML model packs and version metadata |
| `%PROGRAMDATA%\PixelmatorPro\Profiles\` | Shared ICC profiles pushed to all users |
| `%PROGRAMDATA%\PixelmatorPro\Presets\` | Machine-wide export presets and brush libraries |
| `%LOCALAPPDATA%\PixelmatorPro\Logs\` | Application and exporter log files |

| Setting | Default | Notes |
|---|---|---|
| Autosave interval | 120 s | Range 30 to 900 s, editable in Preferences |
| Update channel | Stable | Switch to Beta to receive preview builds |
| Log level | Warning | Set to Debug in `Preferences.plist` for support captures |
| Telemetry | Off | Opt-in only, writes to `%LOCALAPPDATA%\PixelmatorPro\telemetry` |
| GPU acceleration | On | Disable for older DX11 drivers showing artifacts |
| Scratch disk | `%LOCALAPPDATA%\Temp` | Move to a fast SSD for large documents |
| Default color space | sRGB | Change to AdobeRGB for print workflows |

## Format Comparison

| Format | Bit depth | Alpha channel | Compression | Best for |
|---|---|---|---|---|
| PSD | 16-bit | Yes, per layer | Lossless | Round-trip editing with other apps |
| TIFF | 16-bit | Yes | Lossless or LZW | Print handoff with ICC profiles |
| PNG | 8 or 16-bit | Yes | Lossless | Web graphics and transparency |
| JPEG | 8-bit | No | Lossy | Social delivery and small files |
| HEIC | 10-bit | Yes | Lossy | Camera roll capture and mobile import |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| New document | Ctrl+N |
| Open file | Ctrl+O |
| Save | Ctrl+S |
| Export as | Ctrl+Shift+E |
| Add adjustment layer | Ctrl+Shift+A |
| New layer | Ctrl+Shift+N |
| Duplicate layer | Ctrl+J |
| Merge down | Ctrl+E |
| ML subject select | Ctrl+Shift+B |
| Toggle layer visibility | Ctrl+, |
| Zoom to fit | Ctrl+0 |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--export` | file path | Exports the document to the given output path |
| `--format` | `png`, `jpeg`, `tiff`, `psd` | Sets the output container format |
| `--quality` | 1 to 100 | Lossy compression quality for JPEG export |
| `--profile` | ICC path | Embeds a specific color profile during export |
| `--batch` | folder path | Converts every supported file in a directory |
| `--model` | `cutout`, `upscale` | Runs a headless ML pass on imported layers |
| `--loglevel` | `debug`, `info`, `warning` | Controls exporter verbosity |
| `--silent` | none | Suppresses the progress window during batch runs |

```bash
ppro.exe --export "C:\exports\final.jpg" --format jpeg --quality 92 --profile "C:\Profiles\AdobeRGB1998.icc"
```

| Exit Code | Meaning |
|---|---|
| 0 | Export completed successfully |
| 1 | Invalid arguments or missing input file |
| 2 | Unsupported format or corrupt source document |
| 3 | ML model unavailable or model cache corrupted |

## Troubleshooting

### ML Cutout Returns an Empty Mask

Subject selection finishes but the resulting layer is fully transparent.

1. Confirm the source image is at least 512x512 pixels before running the cutout.
2. Verify the model pack exists under `%LOCALAPPDATA%\PixelmatorPro\Models\` and is not zero bytes.
3. Open Preferences and re-download the ML model pack.
4. Restart the app and run the cutout again on a fresh layer.
5. If it still fails, set log level to Debug and inspect `Logs\ml-engine.log`.

### Export Fails on CMYK Documents

The exporter reports an unsupported profile when saving CMYK artwork to JPEG.

1. Check the source document's ICC profile in the document info panel.
2. Select an ICC profile installed under `%PROGRAMDATA%\PixelmatorPro\Profiles\`.
3. Pass an explicit `--profile` argument to `ppro.exe` for batch runs.
4. If JPEG is required, convert to RGB first; JPEG has no CMYK path in this build.

### GPU Artifacts or Crashes During Brush Strokes

Canvas renders black tiles or the app closes while painting.

1. Update the graphics driver to the latest vendor build.
2. Disable GPU acceleration in Preferences, then relaunch.
3. Clear the cache folder at `%LOCALAPPDATA%\PixelmatorPro\Caches\`.
4. If artifacts persist, set log level to Debug and capture `Logs\gpu.log` for support.

### Batch Export Skips Files

`--batch` reports success but some files in the folder are not converted.

1. Check file extensions; only PSD, PNG, TIFF, HEIC, and JPEG are accepted.
2. Verify the source folder is not read-only and has space for outputs.
3. Run with `--loglevel debug` to see per-file skip reasons.
4. Confirm no file exceeds the 2 GB per-document limit.

## FAQ

### Does Pixelmator Pro Windows open Apple PSD files without losing layer names?

Yes. Layer names, blend modes, and masks survive round-trip on PSD files saved with a compatible Photoshop version; smart object internals are flattened.

### Can the headless exporter run without a signed-in desktop session?

It can. `ppro.exe` is a console binary and runs under Task Scheduler or a service account, but ML model downloads require an interactive first launch.

### How do I move a user's presets and brush libraries to a new machine?

Copy `%PROGRAMDATA%\PixelmatorPro\Presets\` for shared presets and `%APPDATA%\PixelmatorPro\Preferences.plist` for personal settings, then reinstall the model packs.

## Notes

Pixelmator Pro is a trademark of Pixelmator Team, a part of Apple Inc. This Windows build is described for documentation only; Apple and Microsoft product names belong to their respective owners. Version behavior may change between releases.