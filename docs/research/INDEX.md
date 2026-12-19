# Xbox 360 public research index

Generated: 2026-12-19T19:09:24.649533+00:00

> Discovery and README inspection only. This workflow does not collect or redistribute console firmware, NAND images, game files, keys, or other copyrighted dumps.

## [InvoxiPlayGames/x360-research](https://github.com/InvoxiPlayGames/x360-research)
- Stars: 155 | License: unspecified | Updated: 2026-12-17T11:12:10Z
- my research and reverse engineering notes/utilities relating to the Xbox 360

<details><summary>README excerpt (first 12,000 characters)</summary>

# Emma's Xbox 360 Research Notes

My personal reversing and research notes on the Xbox 360 that I've come to
understand from my own reverse engineering efforts, as well as information I've
gleamed from other projects and learned from other fellow hackers.

This is all in a Git repo in lieu of a solid wiki for documenting Xbox 360
software. If you copy any of it out to a wiki, please attribute back to this
repo.

I'm trying to document as much as I can about:
* Official, offline software (bootloaders, hypervisor, kernel, etc)
* Behaviour of production and devkit hardware and accessories
* "Essential" homebrew (NAND image patches, XeLL/libxenon, Dashlaunch)
* Software exploits

I don't plan on documenting anything relating to Xbox Live, or community-made 
homebrew. I also won't be posting any key material here - although the information
I provide could send you well on your way for finding that out for yourself.

**Please don't let any of this information die with me,** but please don't take it
as entirely your own. And if you're reading this and know anything useful, please
write it down and publish it somewhere, ideally a public wiki or Git repo.
You never know who might need it in the future, when you forget or aren't around.

An additional request is that if you found anything I've written here useful,
please make whatever you make with it open source (or have plans to) - too many
times in this scene has a useful piece of software been made, but decayed over
the years and unable to be fixed as the source code is long gone. Of course,
this choice is still up to you. Please, take the right one.

If you want to contribute to any of these pages, feel free to send a pull request,
and put your name on it. Please don't send LLM slop - I'm making this repo out of
genuine interest to learn and understand this console fully and helping others do
the same, not helping LLM agents make end products with no care for the process.

## Shoutouts

There's too many people to shoutout here. But as for projects and as sources of
information:

* The [Free60 Project](https://github.com/Free60Project), [wiki](https://free60.org/)
  and [libxenon](https://github.com/Free60Project/libxenon).
* emoose's [ExCrypt](https://github.com/emoose/ExCrypt) and
  [idaxex](https://github.com/emoose/idaxex).
* GoobyCorp's [Xbox_360_Crypto](https://github.com/GoobyCorp/Xbox_360_Crypto).
* The [Xenia](https://github.com/xenia-project/xenia) and
  [Xenia-Canary](https://github.com/xenia-canary/xenia-canary/) emulator projects.
* The [RGLoader](https://github.com/RGLoader) project, and the
  [XDKbuild](https://github.com/xvistaman2005/XDKbuild) project.
* [XenonLibrary wiki](https://xenonlibrary.com/wiki/Main_Page)
* [XenonWiki wiki](http://web.archive.org/web/20240502195916/https://www.xenonwiki.com/Main_Page) (Internet Archive Link)
* [DrSchottky's X360 Reversing tutorials](https://www.razielconsole.com/forum/showthread.php?t=943)
* [TEIR1plus2's Xbox-Reversing](https://github.com/TEIR1plus2/Xbox-Reversing)
* [ihatecompvir's x360-hv-notes](https://github.com/ihatecompvir/x360-hv-notes)
* [Grimdoomer's Xbox 360 hypervisor article](https://icode4.coffee/?p=1047)
* [Byrom's Xbox_360_Research](https://github.com/Byrom90/Xbox_360_Research)
* [sanjay900's Santroller](https://github.com/santroller/santroller)
* [Digiex](https://digiex.net/) forums and their large archive of Xbox 360
  dashboards.
* [cOz's XeBuild](https://github.com/cOzInABox/XeBuild)
* ["Xenon" emulator](https://github.com/xenon-emu/Xenon)
* [wurthless-elektroniks's "smc360"](https://github.com/wurthless-elektroniks/smc360)

I likely wouldn't know nearly as much as I do if not for all the great open source
projects detailing how parts of this system work, and all the people behind them. 

And an extra shoutout to folks from the #coding-corner channel in the
[Xbox 360 Hub](https://xbox360hub.com/) Discord.

## Removal Requests

If you've written any of the homebrew that I've documented the internals of, and
you'd like it removed, please don't hesitate to contact me and ask me to delete
it. I'll gladly oblige.


</details>

## [ihatecompvir/x360-hv-notes](https://github.com/ihatecompvir/x360-hv-notes)
- Stars: 16 | License: MIT | Updated: 2026-10-04T10:27:53Z
- Notes from my research reverse engineering the Xbox 360 hypervisor.

<details><summary>README excerpt (first 12,000 characters)</summary>

# x360-hv-notes
Notes and decomped functions from my personal research reverse engineering the Xbox 360 hypervisor.

Some of this information may be wrong or inaccurate. If you spot something wrong, please submit a PR! I don't want to spread misinformation about how things work here.


</details>

## [DanielCoffey1/psu-decomp](https://github.com/DanielCoffey1/psu-decomp)
- Stars: 2 | License: unspecified | Updated: 2026-12-03T03:52:09Z
- Phantasy Star Universe Xbox 360 reverse-engineering research toward a playable native build

<details><summary>README excerpt (first 12,000 characters)</summary>

# Phantasy Star Universe Recompiled (experimental)

A native Windows x64 static recompilation of the Xbox 360 executable, using a pinned ReXGlue runtime. This early playable prototype reaches Chapter 1 Linear Line, with movement, HUD, NPC dialogue, initial saber combat and a save restored after restarting. Later progression is still under test. It is not a finished port or matching decompilation.

Game PowerPC instructions are translated ahead of time to C++ and compiled into psu.exe. The runtime supplies Xbox system services, graphics, input and audio. No emulator executable is launched by the project.

## Download and install (Windows)

Download the installer from the [0.1.0-preview.4 prerelease](https://github.com/DanielCoffey1/psu-decomp/releases/tag/v0.1.0-preview.4).
The repository and release downloads are public; no GitHub account is required.

You need Windows 10/11 x64, .NET Framework 4.8, a Direct3D 12 GPU, your own
USA/Europe Xbox 360 **Phantasy Star Universe ISO**, and at least 8 GB of free space
for the installation in addition to the ISO. The verified story-cutscene fix
requires GPU rasterizer-ordered-view (ROV) support. Setup checks that the ISO's
executable matches the [supported revision](FINDINGS.md).

1. In the release's **Assets**, download
   **PSU-Recompiled-0.1.0-preview.4-win-x64-Setup.exe**. The source ZIP is for
   developers; it does not install the game.
2. Run the installer and click **Browse...** beside **Game ISO** to select your ISO.
   You do not need to mount or extract it first.
3. Choose a **new installation folder**, or keep the default
   `%LOCALAPPDATA%\Programs\PSU Recompiled`. Setup will not overwrite an existing folder.
4. Choose your graphics settings. Leave **Borderless windowed** checked to fill
   the desktop without a title bar. Keep **Create a desktop shortcut** checked.
5. Click **Install game**. Setup verifies the disc revision and extracts game
   data locally. No compiler, administrator access or installation-time download
   is required. Your ISO is left unchanged. Setup also extracts the official Xbox
   360 PSU title icon for the desktop shortcut and launcher window.
6. Open **Phantasy Star Universe Recompiled** on your desktop, or **PSU Launcher.exe**
   in the installation folder. Click **Save & Play**, then choose **Story Mode**
   or **Extra Mode**. Use **New Game** to create an Extra Mode character, or
   **Continue** to load an existing save for the selected mode.

The installer supplies the native executable and runtime. Game assets come from
your ISO; no ISO, original XEX, movies or other disc data are included in the download.
This experimental prerelease is unsigned. See the [release notes](release/RELEASE-NOTES.md)
and [validation record](release/VALIDATION.md) for tested behavior and known issues.

### Resolution, borderless mode and frame rate

- **For 4K:** choose **3840 × 2160 (4K)** and **3× — up to 4K** render scale.
  Borderless mode uses your desktop's display mode; use a 3840 × 2160 desktop for
  4K display output. The window-resolution selector applies when borderless mode
  is off. The render-scale selector controls internal rendering in either mode.
- **For a regular window:** uncheck **Borderless windowed** and choose a window
  resolution. Oversized windows fit the screen without reducing internal render scale.
- **Frame rate is currently 60 FPS.** Testing confirmed that 120 FPS speeds up
  gameplay. 30 FPS, 120 FPS and unlocked mode are unavailable until timing is fixed.
  Higher resolution can reduce performance; movies retain their original resolution.
- Change settings in the launcher before starting the game. Settings apply on the
  next launch; close the running game before starting another copy.

### Extra Mode from the start

Available starting with preview.3.

**Unlock Extra Mode and story-gated missions** is checked by default in both
setup and the launcher. You can create your own offline character immediately
and access mission availability normally tied to campaign progress. Character
levels, mission level/rank requirements and earned rewards still follow the
game's rules; this does not restore online services or online-only content.

The option overrides availability checks without marking the story completed
or writing campaign unlock flags. Uncheck it and relaunch to restore the game's
normal story-based availability. Extra Mode characters use the game's normal
save system. Save at a save point before closing the game.

Mission difficulty is unchanged: Evacuation has level-10 enemies with no entry
level requirement. Creature Discomfort starts at enemy level 5; Annihilation has
level-35 enemies and requires a level-30 character.

Developer launches enable this by default too. Pass
`--psu_unlock_extra_mode=false` for original rules and
`--psu_trace_extra_mode=true` to log the stored and effective availability values.

### Saves, updates and troubleshooting

The launcher remembers all settings when you click **Save settings** or
**Save & Play**. Starting with preview.4, check **Skip launcher
next time (use saved settings)** to start the game directly from the desktop
shortcut. This is off by default. To change settings again, open **PSU Settings**
in the installation folder, or hold **Shift** while opening the desktop shortcut.
You can also run `"PSU Launcher.exe" --settings`. Uncheck the option and save to
restore the normal launcher. Missing or invalid settings and startup errors bring
the settings window back.

Saves are stored in **Documents\psu**, separate from the installation. Existing
development-build saves use the same location. Launcher settings are stored in
`settings.xml` beside the launcher, and logs are in the installation's `bin\logs`.

To update, close the game and install the newer version into a **new folder**.
Your saves remain available. If a desktop shortcut already exists, setup creates
a second shortcut with a date/time suffix; use the new shortcut for the new build.
To uninstall, close the game and remove its installation folder and shortcut.
Keep Documents\psu if you want to retain saves.

If setup reports an unsupported executable, check that you selected the matching
Xbox 360 USA/Europe disc revision. If it reports an existing destination, choose
a new folder. If no shortcut was created, run `PSU Launcher.exe` directly.
Some opening cutscenes still have a bottom black strip; it also occurs at 1×
rendering and its original-console behavior remains unverified. Later chapters
and a complete story playthrough have not yet been verified.

## Build the installer (developers)

The launcher/installer is built using Windows' .NET Framework C# compiler. Build
the native executable and patched GPU using the instructions below before packaging.

```powershell
# Use the verified SDK and patched source tree from the native build below.
# Pass -BuildNative to rebuild the native executable and GPU as part of packaging.
./tools/build-release.ps1 -Sdk $sdk -GpuSource 'C:/path/to/patched/rexglue-source'
./tools/test-release.ps1 -IsoPath 'D:/Games/Phantasy Star Universe.iso'
```

Output: `out/release/PSU-Recompiled-0.1.0-preview.4-win-x64/`, including a single
Setup.exe, source snapshot, build metadata, release notes, validation record and
SHA-256 checksums. Use `-OutputDirectory` to choose a different artifact folder.
Packaging stays local; this script does not publish a GitHub release.

## Build

Requires Windows x64, PowerShell 7, Git, and Visual Studio C++ Build Tools with LLVM/Clang, CMake and Ninja. Use the recorded disc revision in [FINDINGS.md](FINDINGS.md); the build rejects other executable hashes.

```powershell
# Extract your disc locally, excluding the console system-update installer.
./tools/Inspect-Disc.ps1 -IsoPath 'D:/Games/Phantasy Star Universe.iso' -ExtractGame

# Download and verify the pinned SDK, then translate and compile the game.
$sdk = ./tools/setup-sdk.ps1
./tools/build.ps1 -Sdk $sdk

# Build the PSU graphics plugin from the same pinned SDK source.
./tools/build-gpu.ps1 -Sdk $sdk

# Launch the native executable.
./tools/run.ps1
```

Play PSU.cmd launches an already-built project. Keyboard defaults: Enter = Start, Space = A, Backspace = B, X = X/attack, P = Y, I/J/K/L = D-pad, WASD = left stick, Q/E = triggers, V = right-stick click. A controller can also be used; ./tools/run.ps1 -Controller disables keyboard gamepad emulation. Runtime settings expose the other keybindings.

Extracted content, mapped executable dumps, generated translations, caches and binaries stay in ignored local/, generated/ and out/ directories. The original ISO is never modified.

## Native fixes

- Explicit entry points for direct branches and runtime-discovered indirect callbacks.
- Verified virtual-forwarding callbacks referenced by constant tables and registration code.
- A guarded code-generation repair shares one translated loop body between two overlapping entry points, preserving its four backward branches.
- A custom D3D12 GPU plugin wraps XPS/writeback vertex and index addresses to physical backing and applies the corresponding shader-fetch mask. Scratch vertex buffers are re-uploaded on each draw because the pinned runtime does not watch CPU writes through the XPS alias. This correctness workaround may cost performance.
- PSU's Sofdec movie shader has a presentation compatibility path: the native decoder's YUV planes are converted using the game's color constants and uploaded for display. The intro movie now shows video. Decoder, audio and playback timing remain in the translated game. Pass `--no-psu_movie_present` to compare the original graphics path. The movie compatibility path remains enabled.
- The PSU graphics plugin defaults to the D3D12 rasterizer-ordered-view (ROV) render-target path. This fixes the reproduced Chapter 1 corridor/Pannon cutscene blackouts; the host-render-target path lost the final image while the scene texture remained valid. The selected path is logged at startup. `--render_target_path_d3d12=rtv` restores the old path for comparisons. Hardware without ROV support falls back to that path and may retain the issue.
- Keyboard button edges remain available for 120 ms to both UI and game input polling, avoiding missed short taps.

The SDK is pinned by revision and file hashes. Its installed files are not modified. The custom plugin is built separately as rexgpu-psu.dll. Its shader cache is isolated in local/cache-xps.

## Analysis

Launch with `./tools/run.ps1 -Diagnostics` to record file opens, save-container operations, waits of at least 50 ms, guest-present gaps of at least 250 ms, and CSV GPU counters. CSV files stay in ignored `local/traces/`; runtime logs stay beside the executable in `logs/`. Background waits and regular presents during a black image do not by themselves identify its cause. Counters from SDK components compiled without profiling remain zero. Use `--name=value` for GPU options with values (for example `--render_target_path_d3d12=rtv`); the GPU plugin registers its options after initial argument parsing, so separated values are not reliably applied.

Use `-Stage` with both build scripts to produce `psu-staged.exe` and `rexgpu-psu-staged.dll` while the normal build is running. `./tools/run.ps1 -Staged -Diagnostics` launches that pair. Close the running game before replacing its executable or plugin.

Saves use the runtime's Documents/psu profile directory, independently of the repository. Back up that directory before destructive save tests. Save files, screenshots and diagnostics are never committed.

```powershell
./tools/Analyze-Xex.ps1
$env:PSU_DUMP_IMAGE = '1'
./tools/run.ps1
# After closing the game:
Remove-Item Env:PSU_DUMP_IMAGE
python ./tools/discover_callbacks.py --json local/callback-candidates.json
python ./tools/analyze_imports.py --sdk-source local/gpu-source
```

Callback candidates require review before adding manifest hints. Loaded variable imports have already been replaced by runtime addresses, so 

</details>

