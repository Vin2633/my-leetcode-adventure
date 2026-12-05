impl Solution {
    pub fn resulting_string(s: String) -> String {
        if s.len() == 1 {return s;}

        let mut stack: Vec<u8> = Vec::new();

        for c in s.into_bytes() {
            if let Some(&top) = stack.last() {
                if top.abs_diff(c) == 1 || top.abs_diff(c) == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(c);
        }
        String::from_utf8(stack).unwrap()
    }
}

/*
Since alphabet order is considered circular, then difference of ascii value needs to be either 1 or 25
Using a loop to traverse through the string as bytes
Push to stack if not pair, otherwise pop
*/
