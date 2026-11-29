use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Edge {
    to_node: usize,
    weight: usize,
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Node {
    edges: Vec<Edge>,
}
/// 無向重み付きグラフ
pub struct WeightedGraph {
    nodes: Vec<Node>,
}

impl WeightedGraph {
    pub fn new(edges: &[Vec<Edge>]) -> WeightedGraph {
        WeightedGraph {
            nodes: edges.iter().map(|x| Node { edges: x.to_vec() }).collect(),
        }
    }

    /// ダイクストラでnode間の最短距離を求めます。
    /// O((頂点の数 + 辺の数) log 頂点の数)
    /// # Example
    /// ```rust
    /// # use::compete_lib::graph::weighted_graph::WeightedGraph;
    /// // 0 -1- 1 -2- 2 -2- 3   4 -2- 5
    /// // |              |
    /// // --------1------|
    /// let graph = WeightedGraph::from(vec![(0, 1, 1), (1, 2, 2), (2, 3, 2), (0, 3, 1), (4, 5, 2)]);
    /// assert_eq!(Some(1), graph.get_node_distance(0, 3)); // 0 -> 3
    /// assert_eq!(Some(3), graph.get_node_distance(0, 2)); // 0 -> 1 -> 2
    /// assert_eq!(Some(1), graph.get_node_distance(1, 0)); // 1 -> 0
    /// assert_eq!(None, graph.get_node_distance(0, 4)); // None,行く道がない
    /// assert_eq!(Some(0), graph.get_node_distance(0, 0))
    /// ```
    pub fn get_node_distance(&self, from_node_index: usize, to_node_index: usize) -> Option<usize> {
        if from_node_index >= self.nodes.len() || to_node_index >= self.nodes.len() {
            return None;
        }
        let mut heap = BinaryHeap::new();
        let mut distance = vec![None; self.nodes.len()];
        heap.push(Reverse((0, from_node_index)));
        distance[from_node_index] = Some(0);
        while let Some(Reverse((dis, node))) = heap.pop() {
            if distance[node].is_some_and(|d| d < dis) {
                continue;
            }
            if node == to_node_index {
                return Some(dis);
            }
            for edge in &self.nodes[node].edges {
                let next = dis + edge.weight;
                if distance[edge.to_node].is_some_and(|d| d <= next) {
                    continue;
                };
                distance[edge.to_node] = Some(next);
                heap.push(Reverse((next, edge.to_node)));
            }
        }
        None
    }
    /// ダイクストラ+経路復元でnode間の最短距離での経路を求めます。
    /// O((頂点の数 + 辺の数) log 頂点の数)
    ///
    /// # Examples
    /// ```rust
    /// # use::compete_lib::graph::weighted_graph::WeightedGraph;
    /// // 0 -- 1 -- 2 -- 3   4 -- 5
    /// // |              |
    /// // ---------------|
    /// let graph = WeightedGraph::from(vec![(0,1,1),(1,2,1),(2,3,1),(0,3,1),(4,5,1)]);
    /// assert_eq!(Some(vec![0,3]), graph.get_node_route(0,3)); // 0 -> 3
    /// assert_eq!(Some(vec![0,1,2]), graph.get_node_route(0,2)); // 0 -> 1 -> 2
    /// assert_eq!(Some(vec![1,0]), graph.get_node_route(1,0)); // 1 -> 0
    /// assert_eq!(None, graph.get_node_route(0,4)); // None,行く道がない
    /// assert_eq!(Some(vec![0]), graph.get_node_route(0,0));
    /// assert_eq!(3, graph.get_node_route(0,2).unwrap().len()); // lenが始点終点含め通ったnode数になる
    /// assert_eq!(2, graph.get_node_route(0,2).unwrap().len() - 1); // len - 1がedgeの重みを1としたときの距離になる
    /// ```
    pub fn get_node_route(
        &self,
        from_node_index: usize,
        to_node_index: usize,
    ) -> Option<Vec<usize>> {
        if from_node_index >= self.nodes.len() || to_node_index >= self.nodes.len() {
            return None;
        }
        let mut heap = BinaryHeap::new();
        let mut distance = vec![None; self.nodes.len()];
        let mut prev = vec![None; self.nodes.len()];
        distance[from_node_index] = Some(0);
        heap.push(Reverse((0, from_node_index)));

        while let Some(Reverse((dis, node))) = heap.pop() {
            if distance[node].is_some_and(|d| d < dis) {
                continue;
            }
            if node == to_node_index {
                // 到着、経路復元
                let mut route = vec![to_node_index];
                let mut curr = to_node_index;
                while let Some(num) = prev[curr] {
                    route.push(num);
                    curr = num;
                }
                route.reverse();
                return Some(route);
            }
            for edge in &self.nodes[node].edges {
                let next = dis + edge.weight;
                if distance[edge.to_node].is_some_and(|d| d <= next) {
                    continue;
                };
                prev[edge.to_node] = Some(node);
                distance[edge.to_node] = Some(next);
                heap.push(Reverse((dis + edge.weight, edge.to_node)));
            }
        }
        None
    }
}

impl From<Vec<(usize, usize, usize)>> for WeightedGraph {
    fn from(item: Vec<(usize, usize, usize)>) -> Self {
        let mut nodes = vec![];
        for (from_index, to_index, weight) in item {
            if nodes.len() <= from_index {
                nodes.resize(from_index + 1, Node { edges: vec![] });
            }
            if nodes.len() <= to_index {
                nodes.resize(to_index + 1, Node { edges: vec![] });
            }
            nodes[from_index].edges.push(Edge {
                to_node: to_index,
                weight,
            });
            nodes[to_index].edges.push(Edge {
                to_node: from_index,
                weight,
            });
        }
        WeightedGraph { nodes }
    }
}
