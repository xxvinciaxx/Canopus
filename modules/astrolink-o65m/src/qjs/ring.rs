// The o65m dispatcher prefetches next->next before testing for the sentinel.
// An empty list always points back to itself in both directions.
pub(crate) fn object(address: usize, last_offset: usize) -> bool {
    #[cfg(any(test, feature = "target-redmi-watch-5-esim-3-110-078"))]
    let (lo, hi) = (0x60000000, 0x80000000);
    #[cfg(not(any(test, feature = "target-redmi-watch-5-esim-3-110-078")))]
    let (lo, hi) = (0x20000000, 0x40000000);
    address >= lo && address & 3 == 0 && address <= hi - 4 && last_offset <= hi - 4 - address
}

pub(super) fn checked_head(
    sentinel: usize,
    extension: usize,
    read: impl Fn(usize) -> usize,
) -> Option<usize> {
    let word = core::mem::size_of::<usize>();
    let first = read(sentinel + word);
    let last = read(sentinel);
    if !object(first, word)
        || !object(last, word)
        || first == extension
        || last == extension
        || (first == sentinel) != (last == sentinel)
        || read(first) != sentinel
        || read(last + word) != sentinel
    {
        return None;
    }
    Some(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring_requires_both_backlinks_and_never_dereferences_null() {
        let s = 0x61a7c984;
        let n = 0x62000000;
        let w = core::mem::size_of::<usize>();
        let check = |first, last, prev, next| {
            checked_head(s, n + 64, |p| match p {
                a if a == s => last,
                a if a == s + w => first,
                a if a == n => prev,
                a if a == n + w => next,
                _ => panic!("unexpected pointer read"),
            })
        };
        assert_eq!(check(s, s, 0, 0), Some(s));
        assert_eq!(check(n, n, s, s), Some(n));
        for (a, b) in [(0, 0), (0, s), (s, n), (n, s), (n + 1, n), (n + 64, n)] {
            assert_eq!(check(a, b, s, s), None);
        }
        assert_eq!(check(n, n, s, 0), None);
        assert_eq!(check(n, n, 0, s), None);
        assert!(!object(0x7ffffffc, 112));
    }
}
