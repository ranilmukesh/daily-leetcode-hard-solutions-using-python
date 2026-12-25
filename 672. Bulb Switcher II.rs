impl Solution {
    pub fn flip_lights(n: i32, p: i32) -> i32 {
        (1+n.min(3)*p).min(1<<n.min(3))
    }
}
