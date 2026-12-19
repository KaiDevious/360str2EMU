# 360str2EMU

**An open-source Xbox 360 emulation research project.**

360str2EMU aims to grow into a full-system Xbox 360 emulator: hardware modeling, Xenon CPU execution, Xenos graphics, system software, storage, controllers, audio, networking, and game compatibility.

This repository starts with a small, testable Rust foundation. It is **not yet an emulator** and cannot boot a dashboard, run XEX files, or play games. Each subsystem will be implemented and validated incrementally.

## Project principles

- **Accuracy before appearance:** a dashboard mockup is not hardware emulation.
- **Evidence-based compatibility:** only claim support backed by tests and reproducible results.
- **Modular architecture:** CPU, memory, graphics, kernel, devices, and frontends remain separable.
- **Preserve user data:** virtual disks are explicit files; never touch a physical Xbox HDD or NAND.
- **No bundled copyrighted firmware or game files:** users must supply legally obtained system/game data where applicable.
- **Portable development:** core emulation logic should not depend on a particular UI or host OS.

## Current status

| Subsystem | Status |
|---|---|
| Rust workspace and CI | Initial foundation |
| CPU state model | Initial scaffold |
| PowerPC instruction decoder/interpreter | Initial subset implemented |
| Memory bus and MMIO | Not implemented |
| Xenon-specific behavior | Research / not implemented |
| Xenos GPU | Not implemented |
| Hypervisor and kernel | Not implemented |
| NAND / boot chain | Not implemented |
| Dashboard and XEX loading | Not implemented |
| Storage, USB, controllers, audio, network | Not implemented |
| Games | Not supported |

See [the architecture](docs/ARCHITECTURE.md) and [roadmap](docs/ROADMAP.md).

## Development

Requires a recent stable Rust toolchain.

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Important distinction

Xenia is an existing Xbox 360 emulator and a useful reference for research and compatibility comparison. 360str2EMU is a separate project; it does not reuse Xenia code unless a specific compatible license and attribution review is completed.

## License

No license has been selected yet. Until one is added, normal copyright applies; do not assume the code is open for reuse.


### First CPU milestone

The core currently decodes and interprets a small instruction subset: `addi`, `ori`, and unconditional `b` (including AA/LK fields). This is only an initial PowerPC-family subset. It is not yet a complete Xenon CPU, and does not implement exceptions, privileged behavior, floating-point execution, vector instructions, threads, or cycle timing.


### Initial CPU execution milestone

The core currently decodes and interprets a deliberately small PowerPC-family subset:
`addi`, `addis`, `ori`, register `add`, register `or`, and unconditional `b`.
Unsupported record/overflow variants are rejected rather than silently approximated.
This is not a complete Xenon CPU implementation: exceptions, privileged behavior,
condition-register semantics, floating-point/vector instructions, thread scheduling,
and cycle timing remain unimplemented.
