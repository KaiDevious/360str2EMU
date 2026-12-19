//! Foundational, host-independent types for 360str2EMU.

pub mod hypervisor;
//!
//! This crate is scaffolding, not a functioning Xbox 360 emulator.

/// Architectural state container for a PowerPC-family processor.
///
/// The exact Xenon execution model, exception behavior, register semantics,
/// and thread state still need to be specified and validated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

/// Instructions currently understood by the early interpreter.
///
/// This is a deliberately small PowerPC-family subset, not full Xenon ISA support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// mulli RT, RA, SIMM (low 64 bits of the signed product).
    MultiplyImmediate { rt: u8, ra: u8, immediate: i16 },
    /// addi RT, RA, SIMM
    AddImmediate { rt: u8, ra: u8, immediate: i16 },
    /// addis RT, RA, SIMM (immediate shifted left by 16).
    AddImmediateShifted { rt: u8, ra: u8, immediate: i16 },
    /// add RT, RA, RB (OE=0; Rc controls CR0 recording).
    Add {
        rt: u8,
        ra: u8,
        rb: u8,
        record: bool,
    },
    /// subf RT, RA, RB: RT = RB - RA (OE=0; Rc controls CR0 recording).
    SubtractFrom {
        rt: u8,
        ra: u8,
        rb: u8,
        record: bool,
    },
    /// or RA, RS, RB (Rc controls CR0 recording).
    Or {
        ra: u8,
        rs: u8,
        rb: u8,
        record: bool,
    },
    /// ori RA, RS, UIMM
    OrImmediate { ra: u8, rs: u8, immediate: u16 },
    /// xori RA, RS, UIMM
    XorImmediate { ra: u8, rs: u8, immediate: u16 },
    /// xoris RA, RS, UIMM
    XorImmediateShifted { ra: u8, rs: u8, immediate: u16 },
    /// andi. RA, RS, UIMM (always records CR0).
    AndImmediateRecord { ra: u8, rs: u8, immediate: u16 },
    /// andis. RA, RS, UIMM (always records CR0).
    AndImmediateShiftedRecord { ra: u8, rs: u8, immediate: u16 },
    /// Unconditional branch.
    Branch {
        displacement: i32,
        absolute: bool,
        link: bool,
    },
    /// Conditional branch (bc), retaining the encoded BO and BI fields.
    ConditionalBranch {
        bo: u8,
        bi: u8,
        displacement: i16,
        absolute: bool,
        link: bool,
    },
}

/// An instruction word could not be decoded by the implemented subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    UnsupportedOpcode(u8),
    UnsupportedExtendedOpcode(u16),
}

/// Decode one big-endian-decoded 32-bit PowerPC instruction word.
///
/// Supported primary opcodes: addi (14), addis (15), bc (16), b (18), ori (24), and selected opcode-31 forms.
pub fn decode_instruction(word: u32) -> Result<Instruction, DecodeError> {
    let opcode = (word >> 26) as u8;
    match opcode {
        7 => Ok(Instruction::MultiplyImmediate {
            rt: ((word >> 21) & 0x1f) as u8,
            ra: ((word >> 16) & 0x1f) as u8,
            immediate: word as u16 as i16,
        }),
        14 => Ok(Instruction::AddImmediate {
            rt: ((word >> 21) & 0x1f) as u8,
            ra: ((word >> 16) & 0x1f) as u8,
            immediate: word as u16 as i16,
        }),
        15 => Ok(Instruction::AddImmediateShifted {
            rt: ((word >> 21) & 0x1f) as u8,
            ra: ((word >> 16) & 0x1f) as u8,
            immediate: word as u16 as i16,
        }),
        18 => {
            let encoded = (word & 0x03ff_fffc) as i32;
            let displacement = (encoded << 6) >> 6;
            Ok(Instruction::Branch {
                displacement,
                absolute: word & 0b10 != 0,
                link: word & 1 != 0,
            })
        }
        16 => Ok(Instruction::ConditionalBranch {
            bo: ((word >> 21) & 0x1f) as u8,
            bi: ((word >> 16) & 0x1f) as u8,
            displacement: (word & 0x0000_fffc) as u16 as i16,
            absolute: word & 0b10 != 0,
            link: word & 1 != 0,
        }),
        24 => Ok(Instruction::OrImmediate {
            ra: ((word >> 16) & 0x1f) as u8,
            rs: ((word >> 21) & 0x1f) as u8,
            immediate: word as u16,
        }),
        26 => Ok(Instruction::XorImmediate {
            ra: ((word >> 16) & 0x1f) as u8,
            rs: ((word >> 21) & 0x1f) as u8,
            immediate: word as u16,
        }),
        27 => Ok(Instruction::XorImmediateShifted {
            ra: ((word >> 16) & 0x1f) as u8,
            rs: ((word >> 21) & 0x1f) as u8,
            immediate: word as u16,
        }),
        28 => Ok(Instruction::AndImmediateRecord {
            ra: ((word >> 16) & 0x1f) as u8,
            rs: ((word >> 21) & 0x1f) as u8,
            immediate: word as u16,
        }),
        29 => Ok(Instruction::AndImmediateShiftedRecord {
            ra: ((word >> 16) & 0x1f) as u8,
            rs: ((word >> 21) & 0x1f) as u8,
            immediate: word as u16,
        }),
        31 => {
            let extended_opcode = ((word >> 1) & 0x3ff) as u16;
            let rt = ((word >> 21) & 0x1f) as u8;
            let ra = ((word >> 16) & 0x1f) as u8;
            let rb = ((word >> 11) & 0x1f) as u8;
            let record = word & 1 != 0;
            match extended_opcode {
                40 => Ok(Instruction::SubtractFrom { rt, ra, rb, record }),
                266 => Ok(Instruction::Add { rt, ra, rb, record }),
                444 => Ok(Instruction::Or {
                    ra,
                    rs: rt,
                    rb,
                    record,
                }),
                other => Err(DecodeError::UnsupportedExtendedOpcode(other)),
            }
        }
        other => Err(DecodeError::UnsupportedOpcode(other)),
    }
}

/// Update CR0 from a 64-bit result and the XER summary-overflow flag.
fn update_cr0(cpu: &mut CpuState, result: u64) {
    const CR0_LT: u32 = 1 << 31;
    const CR0_GT: u32 = 1 << 30;
    const CR0_EQ: u32 = 1 << 29;
    const XER_SO: u32 = 1 << 31;

    let relation = if (result as i64) < 0 {
        CR0_LT
    } else if result == 0 {
        CR0_EQ
    } else {
        CR0_GT
    };
    cpu.cr = (cpu.cr & 0x0fff_ffff) | relation | ((cpu.xer & XER_SO) >> 3);
}

/// Execute one supported decoded instruction and update the instruction address.
///
/// Unsupported instructions are rejected during decoding. This function does not
/// implement Xenon exceptions, privilege checks, or cycle timing.
pub fn execute_instruction(cpu: &mut CpuState, instruction: Instruction) {
    let next_pc = cpu.pc.wrapping_add(4);
    match instruction {
        Instruction::MultiplyImmediate { rt, ra, immediate } => {
            let operand = immediate as i64 as u64;
            cpu.gpr[rt as usize] = cpu.gpr[ra as usize].wrapping_mul(operand);
            cpu.pc = next_pc;
        }
        Instruction::AddImmediate { rt, ra, immediate } => {
            let base = if ra == 0 { 0 } else { cpu.gpr[ra as usize] };
            cpu.gpr[rt as usize] = base.wrapping_add(immediate as i64 as u64);
            cpu.pc = next_pc;
        }
        Instruction::AddImmediateShifted { rt, ra, immediate } => {
            let base = if ra == 0 { 0 } else { cpu.gpr[ra as usize] };
            let value = (immediate as i64 as u64).wrapping_shl(16);
            cpu.gpr[rt as usize] = base.wrapping_add(value);
            cpu.pc = next_pc;
        }
        Instruction::Add { rt, ra, rb, record } => {
            let result = cpu.gpr[ra as usize].wrapping_add(cpu.gpr[rb as usize]);
            cpu.gpr[rt as usize] = result;
            if record {
                update_cr0(cpu, result);
            }
            cpu.pc = next_pc;
        }
        Instruction::SubtractFrom { rt, ra, rb, record } => {
            let result = cpu.gpr[rb as usize].wrapping_sub(cpu.gpr[ra as usize]);
            cpu.gpr[rt as usize] = result;
            if record {
                update_cr0(cpu, result);
            }
            cpu.pc = next_pc;
        }
        Instruction::Or { ra, rs, rb, record } => {
            let result = cpu.gpr[rs as usize] | cpu.gpr[rb as usize];
            cpu.gpr[ra as usize] = result;
            if record {
                update_cr0(cpu, result);
            }
            cpu.pc = next_pc;
        }
        Instruction::OrImmediate { ra, rs, immediate } => {
            cpu.gpr[ra as usize] = cpu.gpr[rs as usize] | immediate as u64;
            cpu.pc = next_pc;
        }
        Instruction::XorImmediate { ra, rs, immediate } => {
            cpu.gpr[ra as usize] = cpu.gpr[rs as usize] ^ immediate as u64;
            cpu.pc = next_pc;
        }
        Instruction::XorImmediateShifted { ra, rs, immediate } => {
            cpu.gpr[ra as usize] = cpu.gpr[rs as usize] ^ ((immediate as u64) << 16);
            cpu.pc = next_pc;
        }
        Instruction::AndImmediateRecord { ra, rs, immediate } => {
            let result = cpu.gpr[rs as usize] & immediate as u64;
            cpu.gpr[ra as usize] = result;
            update_cr0(cpu, result);
            cpu.pc = next_pc;
        }
        Instruction::AndImmediateShiftedRecord { ra, rs, immediate } => {
            let result = cpu.gpr[rs as usize] & ((immediate as u64) << 16);
            cpu.gpr[ra as usize] = result;
            update_cr0(cpu, result);
            cpu.pc = next_pc;
        }
        Instruction::Branch {
            displacement,
            absolute,
            link,
        } => {
            if link {
                cpu.lr = next_pc;
            }
            cpu.pc = if absolute {
                displacement as i64 as u64
            } else {
                cpu.pc.wrapping_add(displacement as i64 as u64)
            };
        }
        Instruction::ConditionalBranch {
            bo,
            bi,
            displacement,
            absolute,
            link,
        } => {
            // BO is encoded most-significant bit first: BO0 is bit 4.
            let bo0 = bo & 0b1_0000 != 0;
            let bo1 = bo & 0b0_1000 != 0;
            let bo2 = bo & 0b0_0100 != 0;
            let bo3 = bo & 0b0_0010 != 0;

            let ctr_ok = if bo2 {
                true
            } else {
                cpu.ctr = cpu.ctr.wrapping_sub(1);
                (cpu.ctr != 0) != bo3
            };
            let cr_bit = (cpu.cr >> (31 - bi)) & 1 != 0;
            let cond_ok = bo0 || (cr_bit == bo1);

            if link {
                cpu.lr = next_pc;
            }
            if ctr_ok && cond_ok {
                cpu.pc = if absolute {
                    displacement as i64 as u64
                } else {
                    cpu.pc.wrapping_add(displacement as i64 as u64)
                };
            } else {
                cpu.pc = next_pc;
            }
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
        let start =
            usize::try_from(offset).map_err(|_| MemoryError::OutOfBounds { address, length })?;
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
    fn decodes_conditional_branch_fields() {
        // bc with BO=12 (ignore CTR, test CR[BI] == 1), BI=2, BD=+8.
        let word = (16_u32 << 26) | (12 << 21) | (2 << 16) | 8;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::ConditionalBranch {
                bo: 12,
                bi: 2,
                displacement: 8,
                absolute: false,
                link: false,
            })
        );
    }

    #[test]
    fn conditional_branch_tests_condition_register_bit() {
        let mut cpu = CpuState {
            pc: 0x1000,
            cr: 1 << 29, // CR bit index 2 is stored at bit 29.
            ..CpuState::default()
        };
        execute_instruction(
            &mut cpu,
            Instruction::ConditionalBranch {
                bo: 12, // Ignore CTR; branch if selected CR bit is set.
                bi: 2,
                displacement: 0x20,
                absolute: false,
                link: false,
            },
        );
        assert_eq!(cpu.pc, 0x1020);

        cpu.pc = 0x2000;
        cpu.cr = 0;
        execute_instruction(
            &mut cpu,
            Instruction::ConditionalBranch {
                bo: 12,
                bi: 2,
                displacement: 0x20,
                absolute: false,
                link: false,
            },
        );
        assert_eq!(cpu.pc, 0x2004);
    }

    #[test]
    fn conditional_branch_decrements_ctr_and_can_link() {
        let mut cpu = CpuState {
            pc: 0x3000,
            ctr: 2,
            ..CpuState::default()
        };
        execute_instruction(
            &mut cpu,
            Instruction::ConditionalBranch {
                bo: 16, // Ignore CR; decrement CTR and branch while nonzero.
                bi: 0,
                displacement: -4,
                absolute: false,
                link: true,
            },
        );
        assert_eq!(cpu.ctr, 1);
        assert_eq!(cpu.pc, 0x2ffc);
        assert_eq!(cpu.lr, 0x3004);

        cpu.pc = 0x4000;
        cpu.ctr = 1;
        execute_instruction(
            &mut cpu,
            Instruction::ConditionalBranch {
                bo: 16,
                bi: 0,
                displacement: -4,
                absolute: false,
                link: false,
            },
        );
        assert_eq!(cpu.ctr, 0);
        assert_eq!(cpu.pc, 0x4004);
    }

    #[test]
    fn decodes_addis() {
        let word = (15_u32 << 26) | (3 << 21) | (4 << 16) | 0xffff;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::AddImmediateShifted {
                rt: 3,
                ra: 4,
                immediate: -1,
            })
        );
    }

    #[test]
    fn decodes_add_and_or_extended_opcodes() {
        let add = (31_u32 << 26) | (3 << 21) | (4 << 16) | (5 << 11) | (266 << 1);
        let or = (31_u32 << 26) | (6 << 21) | (7 << 16) | (8 << 11) | (444 << 1);
        assert_eq!(
            decode_instruction(add),
            Ok(Instruction::Add {
                rt: 3,
                ra: 4,
                rb: 5,
                record: false
            })
        );
        assert_eq!(
            decode_instruction(or),
            Ok(Instruction::Or {
                ra: 7,
                rs: 6,
                rb: 8,
                record: false
            })
        );
    }

    #[test]
    fn decodes_subf_and_record_form() {
        let subf = (31_u32 << 26) | (3 << 21) | (4 << 16) | (5 << 11) | (40 << 1);
        let subf_record = subf | 1;
        assert_eq!(
            decode_instruction(subf),
            Ok(Instruction::SubtractFrom {
                rt: 3,
                ra: 4,
                rb: 5,
                record: false
            })
        );
        assert_eq!(
            decode_instruction(subf_record),
            Ok(Instruction::SubtractFrom {
                rt: 3,
                ra: 4,
                rb: 5,
                record: true
            })
        );
    }

    #[test]
    fn subf_calculates_rb_minus_ra_and_updates_cr0_when_recording() {
        let mut cpu = CpuState {
            pc: 0x5000,
            cr: 0x0123_4567,
            ..CpuState::default()
        };
        cpu.gpr[4] = 9;
        cpu.gpr[5] = 4;
        execute_instruction(
            &mut cpu,
            Instruction::SubtractFrom {
                rt: 3,
                ra: 4,
                rb: 5,
                record: true,
            },
        );
        assert_eq!(cpu.gpr[3], (-5_i64) as u64);
        assert_eq!(cpu.cr, 0x8123_4567);
        assert_eq!(cpu.pc, 0x5004);
    }

    #[test]
    fn decodes_record_forms_of_add_and_or() {
        let add_record = (31_u32 << 26) | (3 << 21) | (4 << 16) | (5 << 11) | (266 << 1) | 1;
        let or_record = (31_u32 << 26) | (6 << 21) | (7 << 16) | (8 << 11) | (444 << 1) | 1;
        assert_eq!(
            decode_instruction(add_record),
            Ok(Instruction::Add {
                rt: 3,
                ra: 4,
                rb: 5,
                record: true
            })
        );
        assert_eq!(
            decode_instruction(or_record),
            Ok(Instruction::Or {
                ra: 7,
                rs: 6,
                rb: 8,
                record: true
            })
        );
    }

    #[test]
    fn record_form_updates_cr0_for_negative_zero_positive_and_summary_overflow() {
        let mut cpu = CpuState {
            xer: 0,
            ..CpuState::default()
        };
        update_cr0(&mut cpu, (-1_i64) as u64);
        assert_eq!(cpu.cr >> 28, 0b1000);
        update_cr0(&mut cpu, 0);
        assert_eq!(cpu.cr >> 28, 0b0010);
        update_cr0(&mut cpu, 1);
        assert_eq!(cpu.cr >> 28, 0b0100);
        cpu.xer = 1 << 31;
        update_cr0(&mut cpu, 1);
        assert_eq!(cpu.cr >> 28, 0b0101);
    }

    #[test]
    fn add_record_form_updates_cr0_and_preserves_other_cr_fields() {
        let mut cpu = CpuState {
            cr: 0x0123_4567,
            ..CpuState::default()
        };
        cpu.gpr[4] = u64::MAX;
        cpu.gpr[5] = 1;
        execute_instruction(
            &mut cpu,
            Instruction::Add {
                rt: 3,
                ra: 4,
                rb: 5,
                record: true,
            },
        );
        assert_eq!(cpu.gpr[3], 0);
        assert_eq!(cpu.cr, 0x2123_4567);
    }

    #[test]
    fn executes_addis_and_register_arithmetic() {
        let mut cpu = CpuState {
            pc: 0x4000,
            ..CpuState::default()
        };
        cpu.gpr[4] = 0x1000;
        execute_instruction(
            &mut cpu,
            Instruction::AddImmediateShifted {
                rt: 3,
                ra: 4,
                immediate: 2,
            },
        );
        assert_eq!(cpu.gpr[3], 0x21000);
        cpu.gpr[5] = 0x22;
        execute_instruction(
            &mut cpu,
            Instruction::Add {
                rt: 9,
                ra: 3,
                rb: 5,
                record: false,
            },
        );
        assert_eq!(cpu.gpr[9], 0x21022);
        execute_instruction(
            &mut cpu,
            Instruction::Or {
                ra: 10,
                rs: 3,
                rb: 5,
                record: false,
            },
        );
        assert_eq!(cpu.gpr[10], 0x21022);
    }

    #[test]
    fn decodes_negative_relative_branch_displacement() {
        // b -4: LI is a signed, word-aligned 24-bit displacement.
        let word = (18_u32 << 26) | 0x03ff_fffc;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::Branch {
                displacement: -4,
                absolute: false,
                link: false,
            })
        );
    }

    #[test]
    fn executes_absolute_branch_and_relative_branch_without_link() {
        let mut cpu = CpuState {
            pc: 0x8000,
            ..CpuState::default()
        };
        execute_instruction(
            &mut cpu,
            Instruction::Branch {
                displacement: 0x1234,
                absolute: true,
                link: false,
            },
        );
        assert_eq!(cpu.pc, 0x1234);
        assert_eq!(cpu.lr, 0);

        cpu.pc = 0x9000;
        execute_instruction(
            &mut cpu,
            Instruction::Branch {
                displacement: -4,
                absolute: false,
                link: false,
            },
        );
        assert_eq!(cpu.pc, 0x8ffc);
        assert_eq!(cpu.lr, 0);
    }

    #[test]
    fn addis_uses_zero_base_when_ra_is_zero_and_sign_extends() {
        let mut cpu = CpuState::default();
        execute_instruction(
            &mut cpu,
            Instruction::AddImmediateShifted {
                rt: 7,
                ra: 0,
                immediate: -1,
            },
        );
        assert_eq!(cpu.gpr[7], 0xffff_ffff_ffff_0000);
    }

    #[test]
    fn decodes_addi_with_signed_immediate() {
        // addi r3, r4, -1
        let word = (14_u32 << 26) | (3 << 21) | (4 << 16) | 0xffff;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::AddImmediate {
                rt: 3,
                ra: 4,
                immediate: -1
            })
        );
    }

    #[test]
    fn decodes_logical_immediate_instruction_family() {
        let cases = [
            (
                (26_u32 << 26) | (3 << 21) | (4 << 16) | 0x1234,
                Instruction::XorImmediate {
                    ra: 4,
                    rs: 3,
                    immediate: 0x1234,
                },
            ),
            (
                (27_u32 << 26) | (3 << 21) | (4 << 16) | 0x1234,
                Instruction::XorImmediateShifted {
                    ra: 4,
                    rs: 3,
                    immediate: 0x1234,
                },
            ),
            (
                (28_u32 << 26) | (3 << 21) | (4 << 16) | 0x1234,
                Instruction::AndImmediateRecord {
                    ra: 4,
                    rs: 3,
                    immediate: 0x1234,
                },
            ),
            (
                (29_u32 << 26) | (3 << 21) | (4 << 16) | 0x1234,
                Instruction::AndImmediateShiftedRecord {
                    ra: 4,
                    rs: 3,
                    immediate: 0x1234,
                },
            ),
        ];
        for (word, expected) in cases {
            assert_eq!(decode_instruction(word), Ok(expected));
        }
    }

    #[test]
    fn executes_logical_immediate_operations_and_records_cr0_for_andi() {
        let mut cpu = CpuState {
            pc: 0x6000,
            ..CpuState::default()
        };
        cpu.gpr[3] = 0x1234_5678;
        execute_instruction(
            &mut cpu,
            Instruction::XorImmediate {
                ra: 4,
                rs: 3,
                immediate: 0xffff,
            },
        );
        assert_eq!(cpu.gpr[4], 0x1234_a987);
        execute_instruction(
            &mut cpu,
            Instruction::XorImmediateShifted {
                ra: 5,
                rs: 3,
                immediate: 0x00ff,
            },
        );
        assert_eq!(cpu.gpr[5], 0x12cb_5678);
        execute_instruction(
            &mut cpu,
            Instruction::AndImmediateRecord {
                ra: 6,
                rs: 3,
                immediate: 0x0078,
            },
        );
        assert_eq!(cpu.gpr[6], 0x78);
        assert_eq!(cpu.cr >> 28, 0b0100);
        execute_instruction(
            &mut cpu,
            Instruction::AndImmediateShiftedRecord {
                ra: 7,
                rs: 3,
                immediate: 0x1234,
            },
        );
        assert_eq!(cpu.gpr[7], 0x1234_0000);
        assert_eq!(cpu.cr >> 28, 0b0100);
        assert_eq!(cpu.pc, 0x6010);
    }

    #[test]
    fn decodes_ori_fields() {
        // ori r5, r6, 0x1234
        let word = (24_u32 << 26) | (6 << 21) | (5 << 16) | 0x1234;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::OrImmediate {
                ra: 5,
                rs: 6,
                immediate: 0x1234
            })
        );
    }

    #[test]
    fn decodes_relative_branch_and_link() {
        // bl +8
        let word = (18_u32 << 26) | 8 | 1;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::Branch {
                displacement: 8,
                absolute: false,
                link: true
            })
        );
    }

    #[test]
    fn rejects_unknown_primary_opcode() {
        assert_eq!(
            decode_instruction(1 << 26),
            Err(DecodeError::UnsupportedOpcode(1))
        );
    }

    #[test]
    fn executes_addi_with_zero_base_and_sign_extension() {
        let mut cpu = CpuState {
            pc: 0x1000,
            ..CpuState::default()
        };
        execute_instruction(
            &mut cpu,
            Instruction::AddImmediate {
                rt: 3,
                ra: 0,
                immediate: -1,
            },
        );
        assert_eq!(cpu.gpr[3], u64::MAX);
        assert_eq!(cpu.pc, 0x1004);
    }

    #[test]
    fn executes_ori() {
        let mut cpu = CpuState {
            pc: 0x2000,
            ..CpuState::default()
        };
        cpu.gpr[6] = 0x1000;
        execute_instruction(
            &mut cpu,
            Instruction::OrImmediate {
                ra: 5,
                rs: 6,
                immediate: 0x21,
            },
        );
        assert_eq!(cpu.gpr[5], 0x1021);
        assert_eq!(cpu.pc, 0x2004);
    }

    #[test]
    fn executes_branch_and_sets_link_register() {
        let mut cpu = CpuState {
            pc: 0x3000,
            ..CpuState::default()
        };
        execute_instruction(
            &mut cpu,
            Instruction::Branch {
                displacement: 0x20,
                absolute: false,
                link: true,
            },
        );
        assert_eq!(cpu.pc, 0x3020);
        assert_eq!(cpu.lr, 0x3004);
    }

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

    #[test]
    fn decodes_mulli_with_signed_immediate() {
        let word = (7_u32 << 26) | (3 << 21) | (4 << 16) | 0xffff;
        assert_eq!(
            decode_instruction(word),
            Ok(Instruction::MultiplyImmediate {
                rt: 3,
                ra: 4,
                immediate: -1,
            })
        );
    }

    #[test]
    fn executes_mulli_with_signed_immediate_and_wrapping_result() {
        let mut cpu = CpuState {
            pc: 0x5000,
            ..CpuState::default()
        };
        cpu.gpr[4] = 7;
        execute_instruction(
            &mut cpu,
            Instruction::MultiplyImmediate {
                rt: 3,
                ra: 4,
                immediate: -3,
            },
        );
        assert_eq!(cpu.gpr[3], (-21_i64) as u64);
        assert_eq!(cpu.pc, 0x5004);

        cpu.gpr[4] = u64::MAX;
        execute_instruction(
            &mut cpu,
            Instruction::MultiplyImmediate {
                rt: 3,
                ra: 4,
                immediate: 2,
            },
        );
        assert_eq!(cpu.gpr[3], u64::MAX - 1);
    }

}
