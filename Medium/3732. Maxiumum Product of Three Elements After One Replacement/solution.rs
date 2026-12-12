impl Solution {
    pub fn max_product(mut nums: Vec<i32>) -> i64 {
        const MAX: i64 = 100000;
        let (mut second_last, mut last) = (0_i64, 0_i64);

        for num in nums {
            let e = num.abs() as i64;
            if e <= second_last {
                continue;
            }
            if e <= last {
                second_last = e;
                continue;
            }
            second_last = last;
            last = e;
        }

        second_last * last * MAX
    }
}
