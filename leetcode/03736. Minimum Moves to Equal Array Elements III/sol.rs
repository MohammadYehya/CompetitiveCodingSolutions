impl Solution {
    pub fn min_moves(mut nums: Vec<i32>) -> i32 {
        let mut c = 0;
        for i in 0..nums.len() - 1 {
            match nums[i].cmp(&nums[i + 1]) {
                std::cmp::Ordering::Less => {
                    c += (nums[i + 1] - nums[i]) * (i + 1) as i32;
                    nums[i] = nums[i + 1];
                }
                std::cmp::Ordering::Greater => {
                    c += nums[i] - nums[i + 1];
                    nums[i + 1] = nums[i];
                }
                std::cmp::Ordering::Equal => {}
            }
        }
        c
    }
}
