# Roadmap

Milestones are goals, not claims of existing functionality.

## M0 — Repository foundation
- [x] Rust workspace
- [x] Core crate and basic unit tests
- [x] CI for formatting, linting, and tests
- [ ] Establish project license and contribution policy

## M1 — CPU research and execution
- [ ] Document Xenon / PowerPC architectural references
- [x] Define initial instruction representation and decoder tests
- [x] Implement initial `addi`, `addis`, `ori`, `add`, `or`, and unconditional `b` subset
- [ ] Expand integer instruction coverage and validate against trusted test vectors
- [ ] Add exceptions, branches, and condition-register semantics
- [ ] Validate against trusted public test vectors

## M2 — Machine and memory
- [x] Research and implement documented 17559 image-page PTE slot geometry
- [ ] Guest address-space abstraction
- [ ] Region mapping and access permissions
- [ ] Validate PTE entry layout and implement guest page translation
- [ ] MMIO device interface
- [ ] Interrupt and timing model
- [ ] Deterministic machine tests

## M3 — Console devices
- [ ] Controller input abstraction (browser Gamepad API plus configurable fallback controls)
- [ ] Provide a dedicated **Dash** action in controller mode; do not depend on the physical Guide button, which may be unavailable to Edge
- [ ] Virtual storage container format
- [ ] USB and optical-media device models
- [ ] Audio and network device interfaces

## M4 — Graphics
- [ ] Xenos research and command model
- [ ] GPU memory and synchronization model
- [ ] Shader translation / execution research
- [ ] Host graphics backend

## M5 — System software
- [ ] Boot and privilege boundary research
- [ ] Executable/container format parsing
- [ ] Kernel and system-call compatibility layer
- [ ] User-provided system data workflow

## M6 — Frontend and compatibility
- [ ] Debugger and trace viewer
- [ ] Virtual console configuration
- [ ] Controller-mode Dash control opens the emulated Xbox 360 dashboard
- [ ] Dashboard boot investigation
- [ ] Homebrew and game compatibility tests

## Non-goals for early milestones
- No fake claim of full-system emulation.
- No dashboard-only mockup presented as an emulator.
- No firmware/game downloads or redistribution.
- No access to or modification of a user's physical Xbox HDD/NAND.
