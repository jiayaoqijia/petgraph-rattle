# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `petgraph`

Copyright (c) 2015 bluss and the petgraph contributors, under the [MIT](licenses/petgraph/LICENSE-MIT) or
[Apache-2.0](licenses/petgraph/LICENSE-APACHE) license. Its source is at
[petgraph/petgraph](https://github.com/petgraph/petgraph).

| Files | Follow |
|:--|:--|
| `petgraph/src/lib.rt` | The interface of the directed `Graph` in version 0.8.3, in its `src/graph_impl`: the names, the signatures and what each method does |
| `petgraph/src/algo.rt` | The order in which `Bfs`, `Dfs` and `toposort` visit the nodes, in its `src/visit/traversal.rs` and `src/algo/mod.rs`, and what `dijkstra` and `connected_components` give |

The code inside is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
