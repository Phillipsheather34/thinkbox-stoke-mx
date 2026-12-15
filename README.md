<h1 align="center">Thinkbox Stoke Mx - Particle Simulation and Node-Based Effects on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Thinkbox Stoke Mx - particle simulation, node graph compositing, motion graphics, Windows VFX</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thinkbox Stoke Mx on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">▶️ Start the Installer</h2>

<p align="center">
  <a href="https://phillipsheather34.github.io/thinkbox-stoke-mx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a GPU-accelerated advection solver for smoke and dust sources, exposed as a new Advect (GPU) node in the Simulation category.
* Fixed a crash when reloading an `.stkmx` project that referenced a deleted cache folder under the project's `SimCache` directory.
* Improved viewport playback by caching simulation frames at half resolution while scrubbing, then re-evaluating at full resolution on release.
* Removed the legacy Magma Flow editor entry from the Tools menu; existing flows open in the node graph and are converted on save.
* Updated the bundled Python runtime to 3.11.9 and refreshed the `stoke.api` bindings for cache path queries.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | GPU advection node, half-res scrubbing cache, Python 3.11.9 |
| 2026.2 | 2025-11-04 | Field cache compression, node graph search, solver stability fixes |
| 2026.1 | 2025-08-21 | New project format, multi-source emitters, viewport color picking |
| 2025.3 | 2025-05-13 | Alembic export fixes, memory leak patch, license dialog rework |
| 2025.2 | 2025-02-27 | Collision shape import, preset browser, startup time reduction |

## Core features

* Build effects shots with a node graph that mixes simulation, geometry, and compositing operators in one tree.
* Simulate particles, smoke, and dust with per-source fields for velocity, turbulence, and drag.
* Emit from imported geometry, cached point clouds, and procedural primitives inside the same scene.
* Cache simulation frames to disk and re-read them for scrubbing without re-solving.
* Export point caches and meshes to Alembic and OpenVDB for use in downstream compositing.
* Drive node parameters with expressions and a bundled Python scripting API.
* Preview simulation and compositing results in the viewport with per-node visibility toggles.

## Migration from previous versions

Version 2026.1 introduced the `.stkmx` project format, which replaces the older `.stoke` project files. Opening a `.stoke` project converts it to the new format on save, and converted projects keep their node graph and simulation settings. The legacy Magma Flow entries are gone from the Tools menu in 2026.3, and any flows that were not converted will open as standard node graphs. Cache folders are now stored relative to the project root rather than in the shared user directory.

Before upgrading, back up your existing projects and copy `%APPDATA%\Thinkbox\StokeMx\presets` to a safe location. Install the new build over the previous version, then launch it once and use File > Import Settings to bring in presets and preferences from the backup. Verify a small project first, then re-save your working projects to the new format.

## FAQ

### Can I open a project saved in 2025.3 with the current build?
Yes. Projects from 2025.x open and convert to the `.stkmx` format when you save. Keep a backup of the original file until you have confirmed the converted project renders as expected.

### Where does Stoke Mx store its simulation cache?
By default the cache lives in a `SimCache` folder inside the project directory. You can change the location per project in the Project Settings panel, and the path is stored relative to the project root so the folder can move with it.

### Does the Python API change between point releases?
The `stoke.api` module keeps its existing functions across 2026.x point releases. The 2026.3 update added cache path query functions, and older scripts continue to run without modification.

### Can I run simulations on a machine without a dedicated GPU?
Yes. The Advect (GPU) node falls back to a CPU solver when no supported GPU is present, and the standard solver nodes do not require one. Expect longer solve times on larger particle counts.

## Notes

Thinkbox and Stoke Mx are trademarks of Thinkbox Software, a division of Amazon Web Services. Windows is a trademark of Microsoft Corporation. Version numbers, dates, and feature descriptions here reflect the current build and may differ from earlier releases.

<!-- m:93e9b3b24a -->
