impl Solution {
    pub fn count_key_changes(s: String) -> i32 {
        s.to_lowercase()
        .chars()
        .fold(('_', 0), |(pre, mut acc), c| {
            if pre != c {
                acc += 1;
            }
            (c, acc)
        })
        .1
        - 1
    }
}
