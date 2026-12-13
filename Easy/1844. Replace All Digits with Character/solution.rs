impl Solution {
    pub fn replace_digits(mut s: String) -> String {
        let b = unsafe { s.as_bytes_mut() };
        for i in (1..b.len()).step_by(2) {
            b[i] = b[i - 1] + (b[i] - b'0');
        }
        s
    }
}
