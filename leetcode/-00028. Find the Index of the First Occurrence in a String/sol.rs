fn main() {
    pub fn str_str(haystack: String, needle: String) -> i32 {
        haystack.find(&needle).map_or(-1, |i| i as i32)
    }
    println!("{}", str_str(String::from("leetcode"), String::from("eet")));
}
