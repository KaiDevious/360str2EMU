//! Research-backed Xbox 360 hypervisor page-table geometry.
//!
//! This models only the address-to-PTE-slot calculation documented for retail
//! dashboard 17559 in x360-hv-notes. It deliberately does not interpret PTE
//! flags or perform address translation because the source notes may be wrong.

/// First guest virtual address in the documented image-page range.
pub const IMAGE_VIRTUAL_BASE: u32 = 0x8000_0000;
/// Exclusive end of the documented image-page range.
pub const IMAGE_VIRTUAL_END: u32 = 0x9000_0000;
/// Image pages are 64 KiB in the inspected routine.
pub const IMAGE_PAGE_SIZE: u32 = 0x1_0000;
/// Base used by the documented PTE slot address formula.
pub const PTE_TABLE_BASE: u64 = 0x0000_0068_01f5_0000;
/// Slot addresses advance by four bytes in the documented formula.
pub const PTE_SLOT_SIZE: u64 = 4;
/// Number of 64 KiB image pages in the 256 MiB virtual range.
pub const IMAGE_PAGE_COUNT: usize =
    ((IMAGE_VIRTUAL_END - IMAGE_VIRTUAL_BASE) / IMAGE_PAGE_SIZE) as usize;

/// Errors from the documented image-page slot calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PteAddressError {
    OutsideImageRange { address: u32 },
    UnalignedImageBase { address: u32 },
}

/// Return the zero-based slot index for a 64 KiB-aligned image virtual base.
///
/// The research helper computes (base_address >> 14 & 0x7ffc) | 0x6801f50000.
/// Dividing the masked offset by four gives this slot index.
pub fn image_pte_slot_index(address: u32) -> Result<usize, PteAddressError> {
    if !(IMAGE_VIRTUAL_BASE..IMAGE_VIRTUAL_END).contains(&address) {
        return Err(PteAddressError::OutsideImageRange { address });
    }
    if address & (IMAGE_PAGE_SIZE - 1) != 0 {
        return Err(PteAddressError::UnalignedImageBase { address });
    }
    Ok(((address >> 16) & 0x0fff) as usize)
}

/// Return the documented PTE slot address for an image virtual base.
pub fn image_pte_slot_address(address: u32) -> Result<u64, PteAddressError> {
    let index = image_pte_slot_index(address)?;
    Ok(PTE_TABLE_BASE + index as u64 * PTE_SLOT_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_and_last_image_pages_map_to_first_and_last_slots() {
        assert_eq!(image_pte_slot_index(0x8000_0000), Ok(0));
        assert_eq!(image_pte_slot_index(0x8fff_0000), Ok(IMAGE_PAGE_COUNT - 1));
        assert_eq!(image_pte_slot_address(0x8000_0000), Ok(PTE_TABLE_BASE));
        assert_eq!(image_pte_slot_address(0x8fff_0000), Ok(PTE_TABLE_BASE + 0x3ffc));
    }

    #[test]
    fn rejects_addresses_outside_documented_range() {
        assert_eq!(
            image_pte_slot_index(0x7fff_0000),
            Err(PteAddressError::OutsideImageRange { address: 0x7fff_0000 })
        );
        assert_eq!(
            image_pte_slot_index(0x9000_0000),
            Err(PteAddressError::OutsideImageRange { address: 0x9000_0000 })
        );
    }

    #[test]
    fn rejects_unaligned_image_bases() {
        assert_eq!(
            image_pte_slot_index(0x8000_1000),
            Err(PteAddressError::UnalignedImageBase { address: 0x8000_1000 })
        );
    }
}
