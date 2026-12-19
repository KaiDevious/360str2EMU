# Hypervisor page-table research (retail 17559)

## Source

This milestone is based on the public research repository
[ihatecompvir/x360-hv-notes](https://github.com/ihatecompvir/x360-hv-notes),
especially its ptes.c file. Its author explicitly warns that some notes and
decompilation may be inaccurate. These are research observations, not an
authoritative Microsoft specification.

## Observed image-page geometry

The notes label the relevant routines as retail dashboard/kernel 17559 and
describe:

- An image virtual-address range beginning at 0x80000000 and ending before
  0x90000000.
- Image-page operations requiring 64 KiB-aligned base addresses.
- A helper that computes a PTE slot address using
  (base_address >> 14 & 0x7ffc) | 0x6801f50000.
- Four-byte increments between slot addresses in the described loop.
- A special mapping for 0x80000000 that the unmap routine refuses to remove.

The formula yields 4096 slots across the 256 MiB range. For aligned image
addresses, the slot index is (address >> 16) & 0x0fff.

## What 360str2EMU implements

emu_core::hypervisor currently implements only:
- range validation;
- 64 KiB alignment validation;
- the zero-based slot-index calculation;
- the corresponding documented slot address;
- boundary and invalid-input tests.

It does not yet model PTE contents, permission bits, valid/present state,
physical-frame mappings, cache invalidation, encryption, locking, RMCI, or
hypervisor calls. The notes contain inconsistent pointer widths and suspicious
control-flow paths, so those semantics must be independently verified before
they become emulator behavior.

## Next research required

1. Confirm the PTE entry width and exact field layout from instruction-level
   disassembly or independent documentation.
2. Determine valid/present, protection, and page-frame fields.
3. Establish how the 17559 hypervisor translates guest effective addresses to
   physical memory, including HRMOR and encrypted/decrypted aliases.
4. Add translation only after tests can be grounded in known examples.
5. Keep the hypervisor address space separate from guest RAM and host pointers.

No firmware, NAND image, encryption key, game image, or other console dump is
included or downloaded by this implementation.
