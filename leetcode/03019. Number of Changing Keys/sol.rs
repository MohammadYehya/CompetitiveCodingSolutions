// Fold Solution
// impl Solution {
//     pub fn count_key_changes(s: String) -> i32 {
//         s.to_lowercase()
//         .chars()
//         .fold(('_', 0), |(pre, mut acc), c| {
//             if pre != c {
//                 acc += 1;
//             }
//             (c, acc)
//         })
//         .1
//         - 1
//     }
// }

// Windows Solution
impl Solution {
    pub fn count_key_changes(s: String) -> i32 {
        s.as_bytes()
            .windows(2)
            .filter(|w| !w[0].eq_ignore_ascii_case(&w[1]))
            .count() as i32
    }
}
