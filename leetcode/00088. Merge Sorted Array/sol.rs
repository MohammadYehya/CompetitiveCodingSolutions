// Insertion Solution
// impl Solution {
//     pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
//     let mut i: usize = 0;
//     let mut j: usize = 0;
//     let mut c: usize = 0;
//     while i < m as usize + c && j < n as usize {
//         if nums1[i] > nums2[j] {
//             nums1.insert(i, nums2[j]);
//             nums1.pop();
//             j += 1;
//             c += 1;
//         }
//         i += 1;
//     }
//     while j < n as usize {
//         nums1.insert(i, nums2[j]);
//         nums1.pop();
//         i += 1;
//         j += 1;
//     }
//     }
// }

// Three Pointer Solution (filling from the back)
impl Solution {
    pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
        let mut i = m as usize;
        let mut j = n as usize;
        while j > 0 {
            if i > 0 && nums1[i - 1] > nums2[j - 1] {
                nums1[i + j - 1] = nums1[i - 1];
                i -= 1;
            } else {
                nums1[i + j - 1] = nums2[j - 1];
                j -= 1;
            }
        }
    }
}
