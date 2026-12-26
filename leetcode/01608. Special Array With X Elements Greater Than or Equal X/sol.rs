impl Solution {
    pub fn special_array(nums: Vec<i32>) -> i32 {
        for x in 1..=nums.len() {
            let mut c = 0;
            for i in &nums {
                if *i >= x as i32 {
                    c += 1;
                }
                if c > x {
                    break;
                }
            }
            if x == c {
                return x as i32;
            }
        }
        -1
    }
}
