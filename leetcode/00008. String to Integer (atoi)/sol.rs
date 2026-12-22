impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        let mut n :i32 = 0;
    let mut str = s.trim().chars().peekable();
    let sign = match str.peek() {
        Some('-') => {
            str.next();
            -1
        }
        Some('+') => {
            str.next();
            1
        }
        _ => 1,
    };
    for c in str {
        if c.is_ascii_digit() {
            n = n.saturating_mul(10).saturating_add((c as i32 - '0' as i32) * sign);
        } else {
            return n;
        }
    }
    n
    }
}
