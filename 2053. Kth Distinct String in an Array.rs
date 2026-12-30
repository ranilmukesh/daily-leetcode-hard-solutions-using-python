impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        use std::collections::HashMap;
        let mut count = HashMap::new();
        for s in &arr { *count.entry(s).or_insert(0) += 1; }
        let mut left = k;
        for s in &arr {
            if count[s] == 1 {
                left -= 1;
                if left == 0 { return s.clone(); }
            }
        }
        String::new()
    }
}
