impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        for i in 0..=s.len() / 2 {
            if s.as_bytes()[i] == s.as_bytes()[s.len() - 1 - i] {
                return i as i32;
            }
        }
        -1
    }
}
