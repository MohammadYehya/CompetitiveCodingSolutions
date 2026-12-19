impl Solution {
    pub fn reverse(mut x: i32) -> i32 {
    // let mut store = 0;
    // let neg = x.signum();
    // x = x.abs();
    // while x > 0 {
    //     store = store * 10 + x % 10;
    //     x /= 10;
    // }
    // store * neg

    let mut store: i32 = 0;
    while x != 0 {
        let a = x % 10;
        x /= 10;
        store = match store.checked_mul(10).and_then(|i| i.checked_add(a)) {
            Some(v) => v,
            None => return 0,
        };
    }
    store
}
}
