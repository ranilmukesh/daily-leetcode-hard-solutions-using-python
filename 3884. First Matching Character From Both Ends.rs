impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut left: usize = 0;
        let mut right: usize = bytes.len() - 1;

        unsafe {
            while left <= right {
                if *bytes.get_unchecked(left) == *bytes.get_unchecked(right) {
                    return left as i32;
                }
                left += 1;
                right -= 1;
            }
        }
        -1
    }
}
