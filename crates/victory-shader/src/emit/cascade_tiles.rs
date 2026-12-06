//! The cascade compute pass's tile-list UAV stores packed 32-bit integers.

pub const REVISION: &str = "cascade-tile-u32-1";

pub(super) fn accesses_tile_list(offset: usize) -> bool {
    // The pair of accesses through table 0 + 0x780. The other typed loads
    // use different descriptors.
    matches!(offset, 0x7e44 | 0x7e68)
}

pub fn applies_to_hash(hash: &[u8]) -> bool {
    const CASCADE: [u8; 32] = [
        0x19, 0x1e, 0xca, 0xed, 0x66, 0xee, 0xa3, 0xb1, 0x25, 0xd2, 0xe4, 0x12, 0xaa, 0xab, 0x98,
        0xc1, 0xb4, 0x1b, 0x53, 0x56, 0x39, 0x95, 0xfa, 0x56, 0x3f, 0x84, 0xf3, 0x58, 0x6d, 0x84,
        0x64, 0x6f,
    ];
    hash == CASCADE
}

pub fn applies_to(container: &[u8]) -> bool {
    container.len() == 15072 && applies_to_hash(blake3::hash(container).as_bytes())
}
