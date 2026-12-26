impl Solution {
    pub fn get_least_frequent_digit(mut n: i32) -> i32 {
        let mut count = [0; 10];
        while n > 0 {
            count[(n % 10) as usize] += 1;
            n = n / 10;
        }
        let mut min = 100;
        let mut idx = 0;
        for i in 0..10 {
            if count[i] > 0 && count[i] < min {
                min = count[i];
                idx = i;
            }
        }
        idx as i32
    }
}
