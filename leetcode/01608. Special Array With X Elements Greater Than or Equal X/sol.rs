// Bruteforce Solution
// impl Solution {
//     pub fn special_array(nums: Vec<i32>) -> i32 {
//         for x in 1..=nums.len() {
//             let mut c = 0;
//             for i in &nums {
//                 if *i >= x as i32 {
//                     c += 1;
//                 }
//                 if c > x {
//                     break;
//                 }
//             }
//             if x == c {
//                 return x as i32;
//             }
//         }
//         -1
//     }
// }

// Iterator Solution
// impl Solution {
//     pub fn special_array(nums: Vec<i32>) -> i32 {
//         for x in 1..=nums.len() as i32 {
//             let count = nums.iter().filter(|&&value| value >= x).count() as i32;
//             if count == x {
//                 return x;
//             }
//         }
//         -1
//     }
// }

// Counting Solution
impl Solution {
    pub fn special_array(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut count = vec![0; n + 1];
        for x in nums {
            count[(x as usize).min(n)] += 1;
        }
        let mut total = 0;
        for x in (1..=n).rev() {
            total += count[x];
            if total == x {
                return x as i32;
            }
        }
        -1
    }
}
