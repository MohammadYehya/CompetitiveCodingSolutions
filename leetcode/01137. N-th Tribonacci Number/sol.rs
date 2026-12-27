impl Solution {
    pub fn tribonacci(n: i32) -> i32 {
        let mut v = vec![0, 1, 1];
        (2..n).for_each(|_| v.push(v.iter().rev().take(3).sum()));
        *v.get(n as usize).unwrap()
    }
}
