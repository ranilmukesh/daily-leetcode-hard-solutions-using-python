impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn g(x: i64, y: i64) -> i64 { if y == 0 { x } else { g(y, x % y) } }
        let l = |x, y| x / g(x, y) * y; let [a, b, c] = [a, b, c].map(i64::from);
        let (ab, ac, bc,abc) = (l(a, b), l(a, c), l(b, c),l(l(a,b),c));
        1+(0..31).fold(0, |x, i| {
            let m = x | 1 << 30 - i;
            if m/a+m/b+m/c-m/ab-m/ac-m/bc+m/abc < n as _ { m } else { x }
        }) as i32 
    }
}
