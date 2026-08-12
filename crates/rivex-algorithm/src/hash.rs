pub const FNV_OFFSET_32: u32 = 0x811c9dc5;
pub const FNV_PRIME_32: u32 = 0x01000193;
pub const FNV_OFFSET_64: u64 = 0xcbf29ce484222325;
pub const FNV_PRIME_64: u64 = 0x100000001b3;

pub fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut h = FNV_OFFSET_32;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(FNV_PRIME_32);
    }
    h
}

pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h = FNV_OFFSET_64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME_64);
    }
    h
}

const XX_PRIME_32_1: u32 = 0x9e3779b1;
const XX_PRIME_32_2: u32 = 0x85ebca77;
const XX_PRIME_32_3: u32 = 0xc2b2ae3d;
const XX_PRIME_32_4: u32 = 0x27d4eb2f;
const XX_PRIME_32_5: u32 = 0x165667b1;

pub fn xxhash32(bytes: &[u8], seed: u32) -> u32 {
    let mut h: u32;
    let len = bytes.len();
    let mut i = 0;

    if len >= 16 {
        let mut v1 = seed.wrapping_add(XX_PRIME_32_1).wrapping_add(XX_PRIME_32_2);
        let mut v2 = seed.wrapping_add(XX_PRIME_32_2);
        let mut v3 = seed;
        let mut v4 = seed.wrapping_sub(XX_PRIME_32_1);

        while i + 16 <= len {
            v1 = round32(v1, read_u32(&bytes[i..]));
            v2 = round32(v2, read_u32(&bytes[i + 4..]));
            v3 = round32(v3, read_u32(&bytes[i + 8..]));
            v4 = round32(v4, read_u32(&bytes[i + 12..]));
            i += 16;
        }

        h = v1
            .rotate_left(1)
            .wrapping_add(v2.rotate_left(7))
            .wrapping_add(v3.rotate_left(12))
            .wrapping_add(v4.rotate_left(18));
        h = merge_round32(h, v1);
        h = merge_round32(h, v2);
        h = merge_round32(h, v3);
        h = merge_round32(h, v4);
    } else {
        h = seed.wrapping_add(XX_PRIME_32_5);
    }

    h = h.wrapping_add(len as u32);

    while i + 4 <= len {
        h = h.wrapping_add(read_u32(&bytes[i..]).wrapping_mul(XX_PRIME_32_3));
        h = h.rotate_left(17).wrapping_mul(XX_PRIME_32_4);
        i += 4;
    }

    while i < len {
        h = h.wrapping_add((bytes[i] as u32).wrapping_mul(XX_PRIME_32_5));
        h = h.rotate_left(11).wrapping_mul(XX_PRIME_32_1);
        i += 1;
    }

    avalanche32(h)
}

#[inline]
fn read_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

#[inline]
fn round32(acc: u32, input: u32) -> u32 {
    let acc = acc.wrapping_add(input.wrapping_mul(XX_PRIME_32_2));
    acc.rotate_left(13).wrapping_mul(XX_PRIME_32_1)
}

#[inline]
fn merge_round32(acc: u32, val: u32) -> u32 {
    let acc = acc ^ round32(0, val);
    acc.rotate_left(1).wrapping_mul(5).wrapping_add(XX_PRIME_32_4)
}

#[inline]
fn avalanche32(mut h: u32) -> u32 {
    h ^= h >> 15;
    h = h.wrapping_mul(XX_PRIME_32_2);
    h ^= h >> 13;
    h = h.wrapping_mul(XX_PRIME_32_3);
    h ^= h >> 16;
    h
}

const XX_PRIME_64_1: u64 = 0x9e3779b97f4a7c15;
const XX_PRIME_64_2: u64 = 0x85ebca77c2b2ae63;
const XX_PRIME_64_3: u64 = 0xc2b2ae3d27d4eb4f;
const XX_PRIME_64_5: u64 = 0x85ebca6b;

pub fn xxhash64(bytes: &[u8], seed: u64) -> u64 {
    let len = bytes.len();
    let mut h: u64;
    let mut i = 0;

    if len >= 32 {
        let mut v1 = seed.wrapping_add(XX_PRIME_64_2).wrapping_add(XX_PRIME_64_1);
        let mut v2 = seed.wrapping_add(XX_PRIME_64_2);
        let mut v3 = seed.wrapping_add(XX_PRIME_64_2.wrapping_mul(2));
        let mut v4 = seed.wrapping_add(XX_PRIME_64_2.wrapping_sub(XX_PRIME_64_1));

        while i + 32 <= len {
            v1 = round64(v1, read_u64(&bytes[i..]));
            v2 = round64(v2, read_u64(&bytes[i + 8..]));
            v3 = round64(v3, read_u64(&bytes[i + 16..]));
            v4 = round64(v4, read_u64(&bytes[i + 24..]));
            i += 32;
        }

        h = v1
            .rotate_left(1)
            .wrapping_add(v2.rotate_left(7))
            .wrapping_add(v3.rotate_left(12))
            .wrapping_add(v4.rotate_left(18));
        h = merge_round64(h, v1);
        h = merge_round64(h, v2);
        h = merge_round64(h, v3);
        h = merge_round64(h, v4);
    } else {
        h = seed.wrapping_add(XX_PRIME_64_5);
    }

    h = h.wrapping_add(len as u64);

    while i + 8 <= len {
        h = merge_round64(h, read_u64(&bytes[i..]).wrapping_mul(XX_PRIME_64_2));
        i += 8;
    }

    while i + 4 <= len {
        h = merge_round64(h, (read_u32(&bytes[i..]) as u64).wrapping_mul(XX_PRIME_64_1));
        i += 4;
    }

    while i < len {
        h = merge_round64(h, (bytes[i] as u64).wrapping_mul(XX_PRIME_64_5));
        i += 1;
    }

    avalanche64(h)
}

#[inline]
fn read_u64(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

#[inline]
fn round64(acc: u64, input: u64) -> u64 {
    let acc = acc.wrapping_add(input.wrapping_mul(XX_PRIME_64_2));
    acc.rotate_left(31).wrapping_mul(XX_PRIME_64_1)
}

#[inline]
fn merge_round64(acc: u64, val: u64) -> u64 {
    let acc = acc ^ round64(0, val);
    acc.rotate_left(1).wrapping_add(XX_PRIME_64_3).wrapping_mul(5)
}

#[inline]
fn avalanche64(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(XX_PRIME_64_2);
    h ^= h >> 29;
    h = h.wrapping_mul(XX_PRIME_64_3);
    h ^= h >> 32;
    h
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xffffffff;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb88320
            } else {
                crc >> 1
            };
        }
    }
    crc ^ 0xffffffff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fnv1a_32_empty() {
        assert_eq!(fnv1a_32(b""), FNV_OFFSET_32);
    }

    #[test]
    fn test_fnv1a_32_known() {
        let h = fnv1a_32(b"a");
        assert_ne!(h, FNV_OFFSET_32);
    }

    #[test]
    fn test_fnv1a_32_deterministic() {
        assert_eq!(fnv1a_32(b"hello"), fnv1a_32(b"hello"));
    }

    #[test]
    fn test_fnv1a_64_empty() {
        assert_eq!(fnv1a_64(b""), FNV_OFFSET_64);
    }

    #[test]
    fn test_fnv1a_64_deterministic() {
        assert_eq!(fnv1a_64(b"hello"), fnv1a_64(b"hello"));
    }

    #[test]
    fn test_fnv1a_32_vs_64_distinct() {
        let h32 = fnv1a_32(b"hello");
        let h64 = fnv1a_64(b"hello");
        assert_ne!(h32 as u64, h64);
    }

    #[test]
    fn test_xxhash32_deterministic() {
        assert_eq!(xxhash32(b"hello", 0), xxhash32(b"hello", 0));
    }

    #[test]
    fn test_xxhash32_seed_changes() {
        assert_ne!(xxhash32(b"hello", 0), xxhash32(b"hello", 1));
    }

    #[test]
    fn test_xxhash32_empty() {
        let h = xxhash32(b"", 0);
        assert_ne!(h, 0);
    }

    #[test]
    fn test_xxhash32_aligned() {
        let aligned = b"0123456789abcdef";
        let h1 = xxhash32(aligned, 0);
        let h2 = xxhash32(aligned, 0);
        assert_eq!(h1, h2);
    }

    #[test]
    fn test_xxhash64_deterministic() {
        assert_eq!(xxhash64(b"hello", 0), xxhash64(b"hello", 0));
    }

    #[test]
    fn test_xxhash64_seed_changes() {
        assert_ne!(xxhash64(b"hello", 0), xxhash64(b"hello", 1));
    }

    #[test]
    fn test_xxhash64_empty() {
        let h = xxhash64(b"", 0);
        assert_ne!(h, 0);
    }

    #[test]
    fn test_xxhash64_long_input() {
        let long = vec![0xab; 256];
        let h = xxhash64(&long, 42);
        assert_ne!(h, 0);
    }

    #[test]
    fn test_crc32_empty() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn test_crc32_deterministic() {
        assert_eq!(crc32(b"hello"), crc32(b"hello"));
    }

    #[test]
    fn test_crc32_distinct_inputs() {
        assert_ne!(crc32(b"hello"), crc32(b"world"));
    }

    #[test]
    fn test_crc32_known() {
        assert_eq!(crc32(b"123456789"), 0xcbf43926);
    }
}
