//! How the list of faces finds a name.

/// A hash of a name in the manner of `FxHash`, which the Rust compiler uses for its own tables: it
/// mixes in eight bytes at a time with a rotation and a multiplication. Equal names hash alike;
/// different names rarely do.
pub fn name_hash(name: &str) -> u64 {
    let mut hash: u64 = 0;
    let mut mix = |word: u64| {
        hash = (hash.rotate_left(5) ^ word).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    };
    mix(name.len() as u64);
    let (words, rest) = name.as_bytes().as_chunks::<8>();
    for &word in words {
        mix(u64::from_le_bytes(word));
    }
    if !rest.is_empty() {
        let mut word = [0; 8];
        word[..rest.len()].copy_from_slice(rest);
        mix(u64::from_le_bytes(word));
    }
    hash
}
