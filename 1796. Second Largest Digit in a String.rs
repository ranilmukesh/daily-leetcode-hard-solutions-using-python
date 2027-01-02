impl Solution { pub fn second_highest(s:String)->i32 { let(mut high,mut second)=(-1,-1);
for ch in s.bytes(){if ch.is_ascii_digit(){let d=(ch-b'0')as i32;if d>high{second=high;high=d}else if d<high&&d>second{second=d}}}second } }
