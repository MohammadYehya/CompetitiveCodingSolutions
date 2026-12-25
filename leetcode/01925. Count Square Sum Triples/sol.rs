impl Solution {
    pub fn count_triples(n: i32) -> i32 {
        let mut c: i32 = 0;
        for i in 1..=n {
            for j in i + 1..=n {
                let x = ((i * i + j * j) as f32).sqrt();
                if x.fract() == 0.0 && x <= n as f32 {
                    c += 2;
                }
            }
        }
        c
    }
}
