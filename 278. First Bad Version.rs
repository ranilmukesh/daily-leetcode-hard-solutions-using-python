impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let (mut lo, mut hi) = (1, n);
        // Binary search keeps the first bad version in the range.
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.isBadVersion(mid) { hi = mid; } else { lo = mid + 1; }
        }
        lo
    }
}
