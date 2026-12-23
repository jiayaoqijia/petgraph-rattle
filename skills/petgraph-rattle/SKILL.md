---
name: petgraph-rattle
description: "Use petgraph-rattle, a proved directed graph for Rattle with the Graph of the Rust crate petgraph and its searches: add_node, add_edge, neighbors, find_edge, bfs, dfs, has_path_connecting, toposort, dijkstra and connected_components. Use when Rattle code (.rt files) needs a graph, a reachability check, a build or task order, or shortest paths, when porting Rust code that uses `petgraph`, or when a proof has to say which nodes a path reaches."
license: GPL-3.0-only
---

# petgraph-rattle

A `Graph<N, E>` is a directed graph with a weight on each node and each edge. The contracts are proved, so your own
proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `petgraph-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/petgraph-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "petgraph_rattle")
   local_path_override(module_name = "petgraph_rattle", path = "../petgraph-rattle")
   ```

3. Add `"@petgraph_rattle//petgraph"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use petgraph::algo::{bfs, dfs, dijkstra, has_path_connecting, toposort};
use petgraph::{Direction, Graph, NodeIndex};

let mut g: Graph<&str, u64> = Graph::new();
let a = g.add_node("a");                     // NodeIndex 0
let b = g.add_node("b");
let e = g.add_edge(a, b, 7);                  // panics if an end is not a node
g.neighbors(a);                               // a Vec, the newest edge first
g.neighbors_directed(b, Direction::Incoming); // the sources of the edges into b
if let Some(w) = g.edge_weight_mut(e) { *w = 9; } // None past the end; the ends stay
bfs(&g, a);                                   // a Vec of the nodes reached, in the crate's order
toposort(&g);                                 // Ok(order) or Err(a node of a cycle)
dijkstra(&g, a);                              // Vec<Option<u64>>, one for each node
```

- Graphs are directed. There is no removal of nodes or edges.
- `bfs` and `dfs` give a `Vec` where the crate has the iterators `Bfs` and `Dfs`; `dijkstra` takes the edge weights,
  of type `u64`, as costs.
- `toposort` and `dijkstra` are `#[partial]`, so a `#[total]` caller can't call them. `connected_components` is only
  tested.

## Prove with it

A proof sees a graph as a pair: `g.now.0`, the list of node weights, and `g.now.1`, the list of edges `(source, target,
weight)`. A `NodeIndex` is its number.

| After | The fact is |
|:--|:--|
| `g.add_node(w)` | `result ≡ length g.old.0` and `g.new ≡ (g.old.0 ++ [ w ], g.old.1)` |
| `g.add_edge(a, b, w)` | `result ≡ length g.old.1`, `g.new ≡ (g.old.0, g.old.1 ++ [ (a, b, w) ])` |
| `bfs(g, a)`, `dfs(g, a)` | `get_elem? result k ≡ Some v → Reach n g.now.1 a v`, and `Reach n g.now.1 a v → In result v` |
| `g.node_weight_mut(a)` | `Some w`: `get_elem? g.old.0 a ≡ Some w.old` and `g.new ≡ (set g.old.0 a w.new, g.old.1)`; `None`: `length g.old.0 ≤ a` and `g.new ≡ g.old` |
| `g.neighbors_directed(a, dir)` | `result ≡ ends_below (incoming dir) a g.now.1 (length g.now.1)`: the other ends, newest first |
| `has_path_connecting(g, a, b)` | `result ≡ true → Reach n g.now.1 a b`, and `result ≡ false → Reach … → ⊥` |
| `toposort(g)` | `result ≡ Ok order → Topo n g.now.1 order` |
| `dijkstra(g, a)` | `Witnessed n g.now.1 a result`, and a `Cost n g.now.1 a v c` gives a distance `d ≤ c` |

Here `n` is `length g.now.0`. `Reach`, `In`, `Edge`, `Topo`, `Cost`, `Witnessed` and `ends_below` are in `Rattle.petgraph.specs`.
`Reach` has two rules, `here` and `step`, so a proof that a node can be reached is a chain of edges, and a proof about
every node reached is by induction on it. Import them in a clause with
`ghost { from Rattle.petgraph.specs use Reach, In };`.

## When the build fails

- An open goal names the step and the facts it may use. A search needs its start below `length g.now.0`: it comes from
  `node_count()`, or from the index that `add_node` gave.
- `bazel run //PACKAGE:NAME.dev` lists open goals faster than a build, but gives no verdict. Only `bazel build` does.
- Rattle's own skills, `rattle` and `antt`, help with the language and the proofs.
