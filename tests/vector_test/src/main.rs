// Copyright 2026 The petgraph-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use petgraph::algo::{bfs, connected_components, dfs, dijkstra, has_path_connecting, toposort};
use petgraph::{Direction, EdgeIndex, Graph, NodeIndex};

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn list(items: &[u64]) -> std::vec::Vec<u64> {
    let mut d = 0;
    let mut i = 0;
    while i < items.len() {
        d = mix(d, items[i]);
        i += 1;
    }
    vec![items.len() as u64, d]
}

fn nodes(items: &[NodeIndex]) -> std::vec::Vec<u64> {
    let mut all = std::vec::Vec::new();
    let mut i = 0;
    while i < items.len() {
        all.push(items[i].index() as u64);
        i += 1;
    }
    list(&all)
}

fn opt(v: Option<u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn node(x: u64) -> NodeIndex {
    NodeIndex::new(x as usize)
}

fn direction(d: u64) -> Direction {
    if d == 0 { Direction::Outgoing } else { Direction::Incoming }
}

fn edges(items: &[EdgeIndex]) -> std::vec::Vec<u64> {
    let mut all = std::vec::Vec::new();
    let mut i = 0;
    while i < items.len() {
        all.push(items[i].index() as u64);
        i += 1;
    }
    list(&all)
}

fn edge_opt(e: Option<EdgeIndex>) -> std::vec::Vec<u64> {
    match e {
        Some(e) => vec![e.index() as u64 + 1],
        None => vec![0],
    }
}

fn answer(g: &mut Graph<u32, u64>, op: &[u8], x: &[u64]) -> std::vec::Vec<u64> {
    match op[1] {
        b'z' | b'x' => {
            g.clear();
            vec![]
        }
        b'n' => vec![g.add_node(x[0] as u32).index() as u64],
        b'e' => vec![g.add_edge(node(x[0]), node(x[1]), x[2]).index() as u64],
        b'c' => vec![g.node_count() as u64, g.edge_count() as u64],
        b'w' => match g.node_weight(node(x[0])) {
            Some(w) => vec![*w as u64 + 1],
            None => vec![0],
        },
        b'W' => match g.edge_weight(EdgeIndex::new(x[0] as usize)) {
            Some(w) => vec![*w + 1],
            None => vec![0],
        },
        b'p' => match g.edge_endpoints(EdgeIndex::new(x[0] as usize)) {
            Some((a, b)) => vec![a.index() as u64 + 1, b.index() as u64 + 1],
            None => vec![0, 0],
        },
        b'N' => nodes(&g.neighbors(node(x[0]))),
        b'v' => match g.node_weight_mut(node(x[0])) {
            Some(w) => {
                let old = *w as u64 + 1;
                *w = x[1] as u32;
                vec![old]
            }
            None => vec![0],
        },
        b'V' => match g.edge_weight_mut(EdgeIndex::new(x[0] as usize)) {
            Some(w) => {
                let old = *w + 1;
                *w = x[1];
                vec![old]
            }
            None => vec![0],
        },
        b'M' => nodes(&g.neighbors_directed(node(x[0]), direction(x[1]))),
        b'E' => edges(&g.edges_directed(node(x[0]), direction(x[1]))),
        b'F' => edge_opt(g.first_edge(node(x[0]), direction(x[1]))),
        b'X' => edge_opt(g.next_edge(EdgeIndex::new(x[0] as usize), direction(x[1]))),
        b'f' => {
            let found = match g.find_edge(node(x[0]), node(x[1])) {
                Some(e) => e.index() as u64 + 1,
                None => 0,
            };
            vec![found, g.contains_edge(node(x[0]), node(x[1])) as u64]
        }
        b'B' => nodes(&bfs(g, node(x[0]))),
        b'D' => nodes(&dfs(g, node(x[0]))),
        b'h' => vec![has_path_connecting(g, node(x[0]), node(x[1])) as u64],
        b't' => match toposort(g) {
            Ok(order) => {
                let l = nodes(&order);
                vec![1, l[0], l[1]]
            }
            Err(v) => vec![0, v.index() as u64],
        },
        b'd' => {
            let d = dijkstra(g, node(x[0]));
            let mut all = std::vec::Vec::new();
            let mut i = 0;
            while i < d.len() {
                all.push(opt(d[i]));
                i += 1;
            }
            list(&all)
        }
        b'k' => vec![connected_components(g) as u64],
        _ => vec![999],
    }
}

fn numbers(data: &[u8], mut at: usize) -> (std::vec::Vec<u64>, usize) {
    let mut out = std::vec::Vec::new();
    loop {
        while data[at] == b' ' {
            at += 1;
        }
        if data[at] == b':' || data[at] == b'\n' {
            return (out, at);
        }
        let mut value: u64 = 0;
        while data[at] != b' ' && data[at] != b'\n' {
            value = value * 10 + (data[at] - b'0') as u64;
            at += 1;
        }
        out.push(value);
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut g: Graph<u32, u64> = Graph::new();
    let mut passed = 0u64;
    let mut failed = 0u64;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = &data[from..from + 2];
        let (args, colon) = numbers(&data, from + 2);
        let (expected, end) = numbers(&data, colon + 1);
        let results = answer(&mut g, op, &args);
        if results == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, {}: {:?} and not {:?}", line, op[0] as char, results, expected);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
