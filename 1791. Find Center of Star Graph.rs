impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        edges[0][usize::from(edges[1].contains(&edges[0][1]))]
    }
}
