impl Solution {
    pub fn is_path_crossing(path: String) -> bool {
        let mut pos = (0, 0);
        let mut set = std::collections::HashSet::from([pos]);
        for char in path.chars() {
            match char {
                'N' => {
                    pos.1 += 1;
                }
                'E' => {
                    pos.0 += 1;
                }
                'S' => {
                    pos.1 -= 1;
                }
                'W' => {
                    pos.0 -= 1;
                }
                _ => {}
            }
            if !set.insert(pos) {
                return true;
            }
        }
        false
    }
}
