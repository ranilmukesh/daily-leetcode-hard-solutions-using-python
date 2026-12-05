impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::new();

        for c in s.bytes() {
            if let Some(&top) = stack.last() {
                let diff = (top as i32 - c as i32).abs();

                if diff == 1 || diff == 25 {
                    stack.pop();
                    continue;
                }
            }

            stack.push(c);
        }

        String::from_utf8(stack).unwrap()
    }
}
