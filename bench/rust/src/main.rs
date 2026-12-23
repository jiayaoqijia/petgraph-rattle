// Copyright 2026 The petgraph-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use petgraph::graph::{Graph, NodeIndex};
use petgraph::visit::{Bfs, Dfs};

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
    let mut bfs = Bfs::new(g, NodeIndex::new(a));
    let mut n = 0;
    while bfs.next(g).is_some() {
        n += 1;
    }
    n
}

pub(crate) fn dfs_count(g: &G, a: usize) -> usize {
    let mut dfs = Dfs::new(g, NodeIndex::new(a));
    let mut n = 0;
    while dfs.next(g).is_some() {
        n += 1;
    }
    n
}

pub(crate) fn topo_count(g: &G) -> usize {
    match petgraph::algo::toposort(g, None) {
        Ok(order) => order.len(),
        Err(_) => 0,
    }
}

pub(crate) fn dijkstra_sum(g: &G, a: usize) -> u64 {
    petgraph::algo::dijkstra(g, NodeIndex::new(a), None, |e| *e.weight()).values().sum()
}

fn main() {
    times::all();
}
