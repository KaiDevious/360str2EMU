//! Foundational, host-independent types for 360str2EMU.
//!
//! This crate is scaffolding, not a functioning Xbox 360 emulator.

/// Architectural state container for a PowerPC-family processor.
///
/// The exact Xenon execution model, exception behavior, register semantics,
/// and thread state still need to be specified and validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuState {
    /// General-purpose registers.
    pub gpr: [u64; 32],
    /// Floating-point registers stored as raw IEEE-754 bit patterns.
    pub fpr: [u64; 32],
    /// Instruction address.
    pub pc: u64,
    /// Link register.
    pub lr: u64,
    /// Count register.
    pub ctr: u64,
    /// Condition register.
    pub cr: u32,
    /// Fixed-point exception register.
    pub xer: u32,
    /// Machine state register.
    pub msr: u64,
}

impl Default for CpuState {
    fn default() -> Self {
        Self {
            gpr: [0; 32],
            fpr: [0; 32],
            pc: 0,
            lr: 0,
            ctr: 0,
            cr: 0,
            xer: 0,
            msr: 0,
        }
    }
}

/// Errors returned by bounded memory access helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    AddressOverflow,
    OutOfBounds { address: u64, length: usize },
}

/// A simple bounded byte-addressable memory region.
///
/// This is a host-side test utility, not an Xbox 360 memory map or allocator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatMemory {
    base: u64,
    bytes: Vec<u8>,
}

impl FlatMemory {
    pub fn new(base: u64, size: usize) -> Self {
        Self {
            base,
            bytes: vec![0; size],
        }
    }

    pub fn base(&self) -> u64 {
        self.base
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    fn range(&self, address: u64, length: usize) -> Result<std::ops::Range<usize>, MemoryError> {
        let offset = address
            .checked_sub(self.base)
            .ok_or(MemoryError::OutOfBounds { address, length })?;
        let start = usize::try_from(offset)
            .map_err(|_| MemoryError::OutOfBounds { address, length })?;
        let end = start
            .checked_add(length)
            .ok_or(MemoryError::AddressOverflow)?;
        if end > self.bytes.len() {
            return Err(MemoryError::OutOfBounds { address, length });
        }
        Ok(start..end)
    }

    pub fn read(&self, address: u64, output: &mut [u8]) -> Result<(), MemoryError> {
        let range = self.range(address, output.len())?;
        output.copy_from_slice(&self.bytes[range]);
        Ok(())
    }

    pub fn write(&mut self, address: u64, input: &[u8]) -> Result<(), MemoryError> {
        let range = self.range(address, input.len())?;
        self.bytes[range].copy_from_slice(input);
        Ok(())
    }

    /// Reads a big-endian 32-bit value, matching PowerPC instruction byte order.
    pub fn read_be_u32(&self, address: u64) -> Result<u32, MemoryError> {
        let mut bytes = [0; 4];
        self.read(address, &mut bytes)?;
        Ok(u32::from_be_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_state_starts_zeroed() {
        let cpu = CpuState::default();
        assert_eq!(cpu.pc, 0);
        assert_eq!(cpu.gpr, [0; 32]);
        assert_eq!(cpu.fpr, [0; 32]);
    }

    #[test]
    fn memory_round_trips_bytes() {
        let mut memory = FlatMemory::new(0x1000, 16);
        memory.write(0x1004, &[1, 2, 3, 4]).unwrap();
        let mut output = [0; 4];
        memory.read(0x1004, &mut output).unwrap();
        assert_eq!(output, [1, 2, 3, 4]);
    }

    #[test]
    fn memory_reads_big_endian_words() {
        let mut memory = FlatMemory::new(0, 8);
        memory.write(0, &[0x12, 0x34, 0x56, 0x78]).unwrap();
        assert_eq!(memory.read_be_u32(0).unwrap(), 0x1234_5678);
    }

    #[test]
    fn memory_rejects_out_of_bounds_access() {
        let memory = FlatMemory::new(0x2000, 4);
        assert!(matches!(
            memory.read_be_u32(0x2002),
            Err(MemoryError::OutOfBounds { .. })
        ));
    }

    #[test]
    fn memory_rejects_addresses_below_base() {
        let memory = FlatMemory::new(0x1000, 4);
        let mut byte = [0];
        assert!(matches!(
            memory.read(0x0fff, &mut byte),
            Err(MemoryError::OutOfBounds { .. })
        ));
    }
}
