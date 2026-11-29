// verification-helper: PROBLEM https://judge.yosupo.jp/problem/shortest_path

use compete_lib::graph::weighted_directed_graph::WeightedDirectedGraph;
use proconio::input;

fn main() {
    input! {
        _n:usize,
        m:usize,
        s:usize,
        t:usize,
        uvc:[(usize,usize,usize);m],
    }
    let graph = WeightedDirectedGraph::from(uvc);
    let path = graph.get_node_route(s, t);
    match path {
        Some(path) => {
            // route.len()は通ったnode数、edge数は-1
            println!("{} {}", path.distance, path.route.len() - 1);
            for i in 1..path.route.len() {
                println!("{} {}", path.route[i - 1], path.route[i]);
            }
        }
        None => println!("-1"),
    }
}
