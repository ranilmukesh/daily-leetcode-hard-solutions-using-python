impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut b = s.into_bytes();
        for i in (1..b.len()).step_by(2) {
            b[i] = b[i - 1] + (b[i] - b'0'); // shift the letter on the left
        }
        String::from_utf8(b).unwrap()
    }
}
