impl Solution {
    pub fn decode_message(key: String, message: String) -> String {
        let mut h = std::collections::HashMap::new();
        let mut c = 'a';
        key.chars().for_each(|s| {
            if s != ' ' {
                h.entry(s).or_insert_with(|| {
                    let _c = c;
                    c = (c as u8 + 1) as char;
                    _c
                });
            }
        });
        message
            .chars()
            .map(|s| if s != ' ' { *h.get(&s).unwrap() } else { s })
            .collect()
        }
}
