impl Solution {
    pub fn max_product(mut nums: Vec<i32>) -> i64 {
    // nums = nums.iter().map(|x| x.abs()).collect();
    // nums.sort_unstable();
    // nums.pop().unwrap() as i64 * nums.pop().unwrap() as i64 * 100000

    nums = nums.iter().map(|x| x.abs()).collect();
    let (mut m1, mut m2) = (0, 0);
    for x in nums {
        if m1 < x {
            m2 = m1;
            m1 = x;
        } else if m2 < x {
            m2 = x;
        }
    }
    m1 as i64 * m2 as i64 * 100000
    }
}
