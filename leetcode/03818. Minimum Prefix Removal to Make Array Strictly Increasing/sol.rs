impl Solution {
    pub fn minimum_prefix_length(nums: Vec<i32>) -> i32 {
        let mut c: i32 = nums.len() as i32 - 1;
        for i in (1..nums.len()).rev() {
            if nums[i] > nums[i - 1] {
                c -= 1;
            } else {
                break;
            }
        }
        c
    }
}
