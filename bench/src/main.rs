// Copyright 2026 The petgraph-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use petgraph::{Graph, NodeIndex};

pub(crate) type G = Graph<u32, u64>;

pub(crate) fn new() -> G {
    Graph::new()
}

pub(crate) fn add_node(g: &mut G) {
    g.add_node(0);
}

pub(crate) fn add_edge(g: &mut G, a: usize, b: usize, w: u64) {
    g.add_edge(NodeIndex::new(a), NodeIndex::new(b), w);
}

pub(crate) fn bfs_count(g: &G, a: usize) -> usize {
    petgraph::algo::bfs(g, NodeIndex::new(a)).len()
}

pub(crate) fn dfs_count(g: &G, a: usize) -> usize {
    petgraph::algo::dfs(g, NodeIndex::new(a)).len()
}

pub(crate) fn topo_count(g: &G) -> usize {
    match petgraph::algo::toposort(g) {
        Ok(order) => order.len(),
        Err(_) => 0,
    }
}

pub(crate) fn dijkstra_sum(g: &G, a: usize) -> u64 {
    let d = petgraph::algo::dijkstra(g, NodeIndex::new(a));
    let mut sum = 0;
    let mut i = 0;
    while i < d.len() {
        if let Some(x) = d[i] {
            sum += x;
        }
        i += 1;
    }
    sum
}

fn main() {
    times::all();
}
