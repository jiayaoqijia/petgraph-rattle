// Copyright 2026 The petgraph-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `petgraph`, with which it compares: see README.md. The type
// `G` and the functions below `use` stand for each crate's own.

use crate::{add_edge, add_node, bfs_count, dfs_count, dijkstra_sum, new, topo_count, G};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<40} {:>13}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn ends(nodes: usize, count: usize) -> Vec<(usize, usize, u64)> {
    let mut state = 20261223u64;
    let mut out = Vec::new();
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let a = (state >> 33) as usize % nodes;
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let b = (state >> 33) as usize % nodes;
        // On a large graph, the target is near the source, so that a search from node 0 reaches most nodes.
        let b = if nodes > 1000 { (a + 1 + b % 64).min(nodes - 1) } else { b };
        let (a, b) = if a < b { (a, b) } else if a > b { (b, a) } else { (a, (a + 1) % nodes) };
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        out.push((a, b, (state >> 50) % 100));
    }
    out
}

fn build(nodes: usize, edges: &[(usize, usize, u64)]) -> G {
    let mut g = new();
    for _ in 0..nodes {
        add_node(&mut g);
    }
    for &(a, b, w) in edges {
        add_edge(&mut g, a, b, w);
    }
    g
}

fn size(nodes: usize, count: usize, rounds: usize, with_dijkstra: bool) {
    let edges = ends(nodes, count);
    let g = build(nodes, &edges);
    let (mut best_build, mut best_bfs, mut best_dfs, mut best_topo, mut best_dij) =
        (u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(build(nodes, black_box(&edges)));
        }
        best_build = best_build.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for _ in 0..rounds {
            black_box(bfs_count(black_box(&g), 0));
        }
        best_bfs = best_bfs.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for _ in 0..rounds {
            black_box(dfs_count(black_box(&g), 0));
        }
        best_dfs = best_dfs.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for _ in 0..rounds {
            black_box(topo_count(black_box(&g)));
        }
        best_topo = best_topo.min(start.elapsed().as_nanos() as u64);

        if with_dijkstra {
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(dijkstra_sum(black_box(&g), 0));
            }
            best_dij = best_dij.min(start.elapsed().as_nanos() as u64);
        }
    }
    let shape = format!("{} nodes, {} edges", nodes, count);
    println!("check {}: {} {} {}", shape, bfs_count(&g, 0), dfs_count(&g, 0), topo_count(&g));
    report(&format!("build per edge, {}", shape), best_build, rounds * count);
    report(&format!("bfs, {}", shape), best_bfs, rounds);
    report(&format!("dfs, {}", shape), best_dfs, rounds);
    report(&format!("toposort, {}", shape), best_topo, rounds);
    if with_dijkstra {
        println!("check dijkstra: {}", dijkstra_sum(&g, 0));
        report(&format!("dijkstra, {}", shape), best_dij, rounds);
    }
}

pub fn all() {
    size(300, 1200, 20, true);
    size(100_000, 400_000, 3, true);
}
