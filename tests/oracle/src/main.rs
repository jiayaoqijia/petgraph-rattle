// Copyright 2026 The petgraph-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `petgraph` 0.8.3, on a directed
//! `Graph<u32, u64>`.
//!
//! A case is a line `OP ARGS : RESULTS`, all numbers in base 10. An optional value is 0 for `None`, and the value
//! plus 1 for `Some`. A list of numbers is given by its length and a digest, as `mix` makes it. The operations:
//!
//! - `gz` a new graph; `gx` clear; `gn W` add_node; `ge A B W` add_edge; `gc` node_count and edge_count
//! - `gw A` node_weight; `gW E` edge_weight; `gp E` edge_endpoints, as two optional values
//! - `gN A` neighbors; `gf A B` find_edge and contains_edge
//! - with `D` 0 for `Outgoing` and 1 for `Incoming`: `gM A D` neighbors_directed; `gE A D` edges_directed;
//!   `gF A D` first_edge; `gX E D` next_edge. `A` and `E` may be past the end.
//! - `gv A W` node_weight_mut, writing `W`, and `gV E W` edge_weight_mut: the old weight, as an optional value
//! - `gB A` the order of `Bfs`; `gD A` the order of `Dfs`; `gh A B` has_path_connecting
//! - `gt` toposort: 1 and the order, or 0 and the node of the cycle
//! - `gd A` dijkstra, with the weights as costs: for each node, its optional distance
//! - `gk` connected_components

use petgraph::algo::{connected_components, dijkstra, has_path_connecting, toposort};
use petgraph::graph::{EdgeIndex, Graph, NodeIndex};
use petgraph::visit::{Bfs, Dfs, EdgeRef};
use petgraph::Direction;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn list(items: &[u64]) -> [u64; 2] {
    let mut d = 0;
    for &x in items {
        d = mix(d, x);
    }
    [items.len() as u64, d]
}

fn opt(v: Option<u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn line(out: &mut Vec<u8>, op: &str, args: &[u64], results: &[u64]) {
    write!(out, "{}", op).unwrap();
    for a in args {
        write!(out, " {}", a).unwrap();
    }
    write!(out, " :").unwrap();
    for r in results {
        write!(out, " {}", r).unwrap();
    }
    writeln!(out).unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let rounds: u64 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(600);
    let mut random = Random { state: 2026 };
    let mut out = Vec::new();

    for _ in 0..rounds {
        let mut g: Graph<u32, u64> = Graph::new();
        line(&mut out, "gz", &[], &[]);
        // A third of the rounds add edges only forward, so that toposort finds an order; a third add few edges, so
        // that the graph falls apart into components; a third add any edge, loops included.
        let kind = random.below(3);
        let steps = 20 + random.below(60);
        for _ in 0..steps {
            let n = g.node_count() as u64;
            let m = g.edge_count() as u64;
            let choice = random.below(30);
            if n == 0 || choice < 4 {
                let w = random.below(1000) as u32;
                let a = g.add_node(w);
                line(&mut out, "gn", &[w as u64], &[a.index() as u64]);
                continue;
            }
            match choice {
                4..=9 => {
                    if kind == 1 && random.below(3) != 0 {
                        continue;
                    }
                    let mut a = random.below(n);
                    let mut b = random.below(n);
                    // Now and then the same two ends again, so that two edges join the same nodes.
                    if m > 0 && random.below(5) == 0 {
                        let last = g.edge_endpoints(EdgeIndex::new(m as usize - 1)).unwrap();
                        a = last.0.index() as u64;
                        b = last.1.index() as u64;
                    }
                    if kind == 0 {
                        if a == b {
                            continue;
                        }
                        if a > b {
                            std::mem::swap(&mut a, &mut b);
                        }
                    }
                    let w = random.below(100);
                    let e = g.add_edge(NodeIndex::new(a as usize), NodeIndex::new(b as usize), w);
                    line(&mut out, "ge", &[a, b, w], &[e.index() as u64]);
                }
                10 => {
                    let a = random.below(n + 2);
                    line(&mut out, "gw", &[a], &[opt(g.node_weight(NodeIndex::new(a as usize)).map(|w| *w as u64))]);
                }
                11 => {
                    let e = random.below(m + 2);
                    let ends = g.edge_endpoints(EdgeIndex::new(e as usize));
                    line(&mut out, "gW", &[e], &[opt(g.edge_weight(EdgeIndex::new(e as usize)).copied())]);
                    line(&mut out, "gp", &[e], &[
                        opt(ends.map(|p| p.0.index() as u64)),
                        opt(ends.map(|p| p.1.index() as u64)),
                    ]);
                }
                12 => line(&mut out, "gc", &[], &[n, m]),
                13 => {
                    let a = random.below(n);
                    let ns: Vec<u64> = g.neighbors(NodeIndex::new(a as usize)).map(|x| x.index() as u64).collect();
                    line(&mut out, "gN", &[a], &list(&ns));
                }
                14 => {
                    let a = random.below(n);
                    let b = random.below(n);
                    let (x, y) = (NodeIndex::new(a as usize), NodeIndex::new(b as usize));
                    let f = g.find_edge(x, y).map(|e| e.index() as u64);
                    line(&mut out, "gf", &[a, b], &[opt(f), g.contains_edge(x, y) as u64]);
                }
                15 | 16 => {
                    let a = random.below(n);
                    let mut bfs = Bfs::new(&g, NodeIndex::new(a as usize));
                    let mut seen = Vec::new();
                    while let Some(x) = bfs.next(&g) {
                        seen.push(x.index() as u64);
                    }
                    line(&mut out, "gB", &[a], &list(&seen));
                }
                17 | 18 => {
                    let a = random.below(n);
                    let mut dfs = Dfs::new(&g, NodeIndex::new(a as usize));
                    let mut seen = Vec::new();
                    while let Some(x) = dfs.next(&g) {
                        seen.push(x.index() as u64);
                    }
                    line(&mut out, "gD", &[a], &list(&seen));
                }
                19 => {
                    let a = random.below(n);
                    let b = random.below(n);
                    let p = has_path_connecting(&g, NodeIndex::new(a as usize), NodeIndex::new(b as usize), None);
                    line(&mut out, "gh", &[a, b], &[p as u64]);
                }
                20 => match toposort(&g, None) {
                    Ok(order) => {
                        let o: Vec<u64> = order.iter().map(|x| x.index() as u64).collect();
                        let l = list(&o);
                        line(&mut out, "gt", &[], &[1, l[0], l[1]]);
                    }
                    Err(cycle) => line(&mut out, "gt", &[], &[0, cycle.node_id().index() as u64]),
                },
                21 | 22 => {
                    let a = random.below(n);
                    let d = dijkstra(&g, NodeIndex::new(a as usize), None, |e| *e.weight());
                    let all: Vec<u64> = (0..n).map(|v| opt(d.get(&NodeIndex::new(v as usize)).copied())).collect();
                    line(&mut out, "gd", &[a], &list(&all));
                }
                28 => {
                    let a = random.below(n + 2);
                    let w = random.below(1000) as u32;
                    let old = g.node_weight_mut(NodeIndex::new(a as usize)).map(|x| std::mem::replace(x, w) as u64);
                    line(&mut out, "gv", &[a, w as u64], &[opt(old)]);
                }
                29 => {
                    let e = random.below(m + 2);
                    let w = random.below(100);
                    let old = g.edge_weight_mut(EdgeIndex::new(e as usize)).map(|x| std::mem::replace(x, w));
                    line(&mut out, "gV", &[e, w], &[opt(old)]);
                }
                24..=27 => {
                    let d = random.below(2);
                    let dir = if d == 0 { Direction::Outgoing } else { Direction::Incoming };
                    let a = random.below(n + 2);
                    let x = NodeIndex::new(a as usize);
                    match choice {
                        24 => {
                            let ns: Vec<u64> = g.neighbors_directed(x, dir).map(|y| y.index() as u64).collect();
                            line(&mut out, "gM", &[a, d], &list(&ns));
                        }
                        25 => {
                            let es: Vec<u64> = g.edges_directed(x, dir).map(|e| e.id().index() as u64).collect();
                            line(&mut out, "gE", &[a, d], &list(&es));
                        }
                        26 => {
                            let f = g.first_edge(x, dir).map(|e| e.index() as u64);
                            line(&mut out, "gF", &[a, d], &[opt(f)]);
                        }
                        _ => {
                            // Walk a whole list at a node, one case for each step, and then past the end.
                            let mut e = g.first_edge(x, dir);
                            while let Some(here) = e {
                                let next = g.next_edge(here, dir);
                                line(&mut out, "gX", &[here.index() as u64, d], &[opt(next.map(|y| y.index() as u64))]);
                                e = next;
                            }
                            let past = m + random.below(3);
                            let next = g.next_edge(EdgeIndex::new(past as usize), dir).map(|y| y.index() as u64);
                            line(&mut out, "gX", &[past, d], &[opt(next)]);
                        }
                    }
                }
                _ => {
                    if random.below(8) == 0 {
                        g.clear();
                        line(&mut out, "gx", &[], &[]);
                    } else {
                        line(&mut out, "gk", &[], &[connected_components(&g) as u64]);
                    }
                }
            }
        }
    }
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(&path, &out).unwrap();
}
