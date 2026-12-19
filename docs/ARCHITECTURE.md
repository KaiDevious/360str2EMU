# Architecture

360str2EMU is intended to become a full-system emulator, not only a game launcher or dashboard renderer.

## Planned layers

1. **Host platform** — windowing, input, audio output, graphics presentation, files, and timing.
2. **Machine model** — address spaces, memory regions, bus routing, interrupts, timers, and device interfaces.
3. **Xenon CPU** — PowerPC-derived instruction decoding/execution, integer and floating-point behavior, exceptions, privileged state, and multiprocessor behavior.
4. **Xenos GPU** — command processing, shader execution, memory access, synchronization, and host graphics translation.
5. **System software** — boot chain, hypervisor boundary, kernel services, executable loading, and system libraries.
6. **Devices** — storage, optical media, USB, controllers, audio, network, and miscellaneous hardware.
7. **Frontend** — debugger, configuration, virtual storage management, and eventually a dashboard/game UI.

## Design rules

- Keep machine state separate from UI state.
- Make guest addresses explicit; do not treat host pointers as guest addresses.
- Route device accesses through defined interfaces rather than ad-hoc host file access.
- Use deterministic unit tests for instruction semantics and device behavior wherever possible.
- Add integration tests with documented inputs and expected outputs.
- Keep unknown hardware behavior explicit and traceable instead of silently guessing.
- Never write to physical console storage. Virtual NAND and disks must be user-selected regular files with clear size and format metadata.

## Current code

The initial `emu-core` crate contains a provisional CPU state container and bounded flat-memory test utility. These are generic foundations only. They do not yet model Xenon accurately, provide a memory map, or execute instructions.

## Research and compatibility

Use public technical documentation and independently obtained test fixtures. Do not commit copyrighted Microsoft firmware, dashboard files, game images, or keys. Any future compatibility claim must identify the tested build, input image provenance, host environment, and result.
