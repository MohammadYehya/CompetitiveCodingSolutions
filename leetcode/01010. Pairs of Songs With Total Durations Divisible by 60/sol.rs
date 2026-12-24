impl Solution {
    pub fn num_pairs_divisible_by60(time: Vec<i32>) -> i32 {
        // let mut c: i32 = 0;
        // for t1 in 0..time.len() {
        //     for t2 in t1 + 1..time.len() {
        //         if (time[t1] + time[t2]) % 60 == 0 {
        //             c += 1;
        //         }
        //     }
        // }
        // c
        let mut counts = [0_i32; 60];
        let mut pairs = 0;

        for t in time {
            let rem = (t % 60) as usize;
            let complement = (60 - rem) % 60;
            
            pairs += counts[complement];
            counts[rem] += 1;
        }

        pairs
    }
}
