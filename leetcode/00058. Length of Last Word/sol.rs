impl Solution {
    pub fn length_of_last_word(s: String) -> i32 {
        s.trim_end().rsplit(' ').next().unwrap_or("").len() as i32
    }
}
