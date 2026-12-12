use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut map: HashMap<&i32, i32> = HashMap::new();
        for op in operations.iter().rev() {
            let (x, y) = (&op[0], op[1]);
            map.insert(x, *map.get(&y).unwrap_or(&y));
        }

        for n in nums.iter_mut() {
            if let Some(&x) = map.get(n) {
                *n = x;
            }
        }

        nums
    }
}
