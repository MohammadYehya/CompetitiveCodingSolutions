impl Solution {
    pub fn missing_rolls(rolls: Vec<i32>, mean: i32, n: i32) -> Vec<i32> {
        let mut missed_rolls = mean * (n + rolls.len() as i32) - rolls.into_iter().sum::<i32>();
        if missed_rolls > 6 * n || missed_rolls < n || missed_rolls < 0 {
            return Vec::new();
        }
        let mut v = vec![missed_rolls / n; n as usize];
        missed_rolls %= n;
        let mut i = 0;
        while missed_rolls > 0 {
            let x = 6.min(v[i] + missed_rolls);
            missed_rolls -= x - v[i];
            v[i] = x;
            i += 1;
        }
        v
    }
}
