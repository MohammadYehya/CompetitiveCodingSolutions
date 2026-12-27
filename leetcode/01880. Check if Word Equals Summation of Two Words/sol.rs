impl Solution {
    pub fn is_sum_equal(first_word: String, second_word: String, target_word: String) -> bool {
        first_word.bytes().fold(0, |acc, c| acc * 10 + c - 97)
        + second_word.bytes().fold(0, |acc, c| acc * 10 + c - 97)
        == target_word.bytes().fold(0, |acc, c| acc * 10 + c - 97)
    }
}
