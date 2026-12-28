impl Solution {
    pub fn gcd_sum(nums: Vec<i32>) -> i64 {
        let mut m = 0;
        let mut v = Vec::with_capacity(nums.len());
        for num in nums {
            m = m.max(num);
            v.push(Self::gcd(num, m))
        }
        v.sort_unstable();
        let n = v.len();
        let mut sum: i64 = 0;
        for i in 0..n / 2 {
            sum += Self::gcd(v[i], v[n - 1 - i]) as i64;
        }
        sum
    }
    pub fn gcd(mut a: i32, mut b: i32) -> i32 {
        while b != 0 {
            let rem = a % b;
            a = b;
            b = rem;
        }
        a
    }
}
