impl Solution {
    pub fn return_to_boundary_count(nums: Vec<i32>) -> i32 {
        let mut c = 0;
        nums.into_iter().fold(0, |mut acc, num| {
            acc += num;
            if acc == 0 {
                c += 1;
            }
            acc
        });
        c
    }
}
