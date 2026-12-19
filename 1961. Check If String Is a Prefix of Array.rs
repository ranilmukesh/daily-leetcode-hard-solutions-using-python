impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut i = 0;
        for w in &words {
            if !s[i..].starts_with(w.as_str()) {  // word must sit exactly at i
                return false;
            }
            i += w.len();
            if i == s.len() {
                return true;
            }
        }
        false
    }
}
