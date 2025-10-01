use ndarray::array;
pub mod graphs;

use crate::graphs::Graph;

fn test_dejkstra() {
    println!("{}", std::stringify!(test_dejkstra));
    let m = array![
        [0, 7, 9, 0, 0, 14],
        [7, 0, 10, 15, 0, 0],
        [9, 10, 0, 11, 0, 2],
        [0, 15, 11, 0, 6, 0],
        [0, 0, 0, 6, 0, 9],
        [14, 0, 2, 0, 9, 0]
    ];
    let size = m.dim().0;
    let g = Graph::from(m);
    for v in 0..size {
        println!("{}: {:?}", v + 1, g.dejkstra(v as i32));
    }
}

fn test_bellman_ford() {
    println!("{}", std::stringify!(test_bellman_ford));
    let m = array![
        [0, -2, 5 ,7],
        [0, 0, 6, 8],
        [-1, 0, 0, 0],
        [0, 3, -4, 0],
    ];
    let size = m.dim().0;
    let g = Graph::from(m);
    for v in 0..size {
        println!("{}: {:?}", v + 1, g.bellman_ford(v as i32));
    }
}
fn main() {
    test_dejkstra();
    println!("");
    test_bellman_ford();
}
