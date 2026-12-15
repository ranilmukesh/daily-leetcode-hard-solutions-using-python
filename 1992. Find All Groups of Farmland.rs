// ...
// I dunno, groups are guaranteed to be a rectangle, so who cares,
// just put the search in the loop.
impl Solution {
    pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        (0..land.len()).fold(Vec::new(), |answer, row_idx| {
            (0..land[row_idx].len()).fold(answer, |mut answer, col_idx| {
                if land[row_idx][col_idx] == 1 {
                    let row_end = land[row_idx + 1..]
                        .iter()
                        .position(|row| row[col_idx] != 1)
                        .map(|pos| row_idx + 1 + pos)
                        .unwrap_or(land.len())
                        - 1;
                    let col_end = land[row_idx][col_idx + 1..]
                        .iter()
                        .position(|&x| x != 1)
                        .map(|pos| col_idx + 1 + pos)
                        .unwrap_or(land[row_idx].len())
                        - 1;

                    answer.push(vec![
                        row_idx as i32,
                        col_idx as i32,
                        row_end as i32,
                        col_end as i32,
                    ]);
                    land[row_idx..=row_end]
                        .iter_mut()
                        .for_each(|row| row[col_idx..=col_end].iter_mut().for_each(|x| *x = 0));
                }

                answer
            })
        })
    }
}
