impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        // Greedy: place a bucket to the right whenever possible, else to the left.
        let cells: Vec<u8> = hamsters.bytes().collect();
        let length = cells.len();
        let mut buckets = vec![false; length];
        let mut count = 0i32;

        for index in 0..length {
            if cells[index] != b'H' {
                continue;
            }

            let covered_left = index > 0 && buckets[index - 1];
            let covered_right = index + 1 < length && buckets[index + 1];
            if covered_left || covered_right {
                continue;
            }

            if index + 1 < length && cells[index + 1] == b'.' {
                buckets[index + 1] = true;
                count += 1;
            } else if index > 0 && cells[index - 1] == b'.' {
                buckets[index - 1] = true;
                count += 1;
            } else {
                return -1;
            }
        }
        count
    }
}
