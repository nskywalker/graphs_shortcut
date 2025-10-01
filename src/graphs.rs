use ndarray::{Array2};
use std::i32;

#[derive(Debug)]
pub struct Edge {
    pub v1: i32,
    pub v2: i32,
    pub w: i32
}


impl Edge {
    pub fn create(v1_: i32, v2_: i32, w_: i32) -> Self {
        Edge { v1: v1_, v2: v2_ , w: w_}
    }
}

pub struct Graph {
    matrix: Array2::<i32>,
}

#[derive(PartialEq, Debug)]
enum State {
    None,
    Seen,
}

impl Graph {
    pub fn from(m: Array2::<i32>) -> Self {
        Graph {matrix: m }
    }
    pub fn dejkstra(&self, v: i32) -> Vec<Edge> {
        let mut ways = Vec::with_capacity(self.matrix.dim().0);
        for _ in 0..ways.capacity() {
            ways.push(i32::MAX);
        }
        let mut visited = Vec::with_capacity(self.matrix.dim().0);
        for _ in 0..visited.capacity() {
            visited.push(State::None);
        }
        if let Some(t) = ways.get_mut(v as usize) {
            *t = 0;
        } else {
            return Vec::new();
        }
        for _ in 0..self.matrix.dim().0 {
            let (min, min_w);
            if let Some((min_, min_w_)) = ways.iter_mut().enumerate()
                    .filter(|&(i, _)| visited[i] == State::None).min_by_key(|(_, x)| **x) {
                        min = min_;
                        min_w = *min_w_;
            } else {
                break;
            }
            
            visited[min] = State::Seen;
            let filtered_ways = ways.iter_mut().enumerate()
                                    .filter(|&(i, _)|visited[i] == State::None)
                                    .filter(|&(i, _)| self.matrix.row(min)[i] != 0);
            for (i, cur_way) in  filtered_ways {
                let weight = min_w + self.matrix.row(min)[i];
                if weight < *cur_way {
                    *cur_way = weight;
                }
            }
        }
        ways.iter().enumerate().map(|x|Edge::create(v + 1, (x.0 + 1) as i32, *x.1)).collect()
    }

    pub fn bellman_ford(&self, v: i32) -> Vec<Edge> {
        let mut ways = Vec::with_capacity(self.matrix.dim().0);
        for i in 0..ways.capacity() {
            if i == v as usize {
                ways.push(0);
            } else {
                let val = match self.matrix.row(v as usize)[i] {
                    0 => i32::MAX,
                    x => x
                };
                ways.push(val);
            }
        }

        let size = self.matrix.dim().0;
        for _ in 0..size - 1 {
            let filtered_rows = self.matrix.rows().into_iter().enumerate().filter(|&(i, _)|i != v as usize);
            for (i, cur_row) in  filtered_rows {
                let row = cur_row.iter().enumerate()
                        .filter(|&(j, _)|j != i).filter(|&(j, _)|j != v as usize).filter(|&(_, x)| *x != 0);
                for (j, val) in row {
                    let (sum, exist_overflow) = ways[i].overflowing_add(*val);
                    if !exist_overflow && sum < ways[j] {
                        ways[j] = sum;
                    }
                }
            }
        }
        ways.iter().enumerate().map(|x|Edge::create(v + 1, (x.0 + 1) as i32, *x.1)).collect()

    }
}