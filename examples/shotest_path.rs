// verification-helper: PROBLEM https://judge.yosupo.jp/problem/shotest_path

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
            println!("{}", path.distance);
            println!("{}", path.route.len());
            for i in 1..path.route.len() {
                println!("{}", path.route[i - 1]);
                println!("{}", path.route[i]);
            }
        }
        None => println!("-1"),
    }
}
