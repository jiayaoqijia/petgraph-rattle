<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">petgraph-rattle</h1>

<p align="center">
  <strong>A directed graph and its searches, proved correct</strong>
  <br />
  The <code>Graph</code> of the Rust crate <a href="https://github.com/petgraph/petgraph"><code>petgraph</code></a>, with its searches, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20petgraph%200.8.3-29%2C920%20cases-blue" alt="tested against petgraph 0.8.3: 29,920 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/petgraph/petgraph"><img src="https://img.shields.io/badge/port%20of-petgraph-dea584?logo=rust&amp;logoColor=white" alt="port of: petgraph" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> - **Proved:** the directed `Graph` with its lists of edges at each node, `neighbors`, `neighbors_directed`,
>   `edges_directed`, `first_edge`, `next_edge`, `find_edge`, `node_weight_mut`, `edge_weight_mut` and the accessors; `bfs`, `dfs` and `has_path_connecting` in full; the answers of
>   `toposort` and `dijkstra` when they return.
> - **Only tested:** that `toposort` and `dijkstra` end, that `toposort` gives `Err` only for a cycle, and
>   `connected_components`.
> - **Missing:** undirected graphs, removing nodes and edges, `StableGraph`, `GraphMap`, and the other algorithms: see [What is missing](#what-is-missing).
> - **Limits:** the searches take time `nodes + edges`, as the crate's do, and `dijkstra` adds a binary heap. But
>   `dijkstra` then passes over all the edges once more, since that pass is what its proof rests on.

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A `Graph<N, E>` keeps its nodes and its edges in two lists, and a node or an edge is its index in one of them. Each
search says in its contract what it finds, in terms of paths along the edges, so a proof about a program that uses it
can reason about paths and not about queues and stacks.

```rust
use petgraph::algo::{bfs, dijkstra, has_path_connecting, toposort};
use petgraph::{Graph, NodeIndex};

let mut g: Graph<&str, u64> = Graph::new();
let fetch = g.add_node("fetch");
let build = g.add_node("build");
let test = g.add_node("test");
g.add_edge(fetch, build, 5);
g.add_edge(build, test, 9);
g.add_edge(fetch, test, 20);

assert!(bfs(&g, fetch).len() == 3);              // each node that a path reaches, once
assert!(has_path_connecting(&g, fetch, test));
assert!(dijkstra(&g, fetch)[test.index()] == Some(14));
match toposort(&g) {
    Ok(order) => assert!(order[0].index() == fetch.index()),
    Err(_) => {}
}
```

| Claim | Basis |
|:--|:--|
| `bfs` and `dfs` give the nodes that a path reaches from the start, and no others | **Proved** |
| `bfs` and `dfs` give them in the crate's order | **Tested** |
| `has_path_connecting` says whether there is a path | **Proved** |
| An order that `toposort` gives has each node once, and each edge goes forward in it | **Proved** |
| Each distance that `dijkstra` gives is the cost of a path, and no path costs less | **Proved** |
| `toposort` and `dijkstra` end, and `toposort` gives `Err` only for a cycle | **Tested** |
| `connected_components` counts as the crate does | **Tested** |
| It gives the same answers as the Rust crate, in 29,920 cases | **Tested** |
| On 100,000 nodes and 400,000 edges, the searches are about as fast as the crate's; adding an edge takes 2.7 times as long | **Measured**, on one machine |

## Features

- **`Graph<N, E>`**, directed, with the crate's names: `new`, `with_capacity`, `add_node`, `add_edge`, `node_count`,
  `edge_count`, `node_weight`, `edge_weight`, `node_weight_mut`, `edge_weight_mut`, `edge_endpoints`, `neighbors`,
  `find_edge`, `contains_edge` and `clear`.
- **The crate's lists of edges**: each node has the newest edge out of it and into it, and each edge the next one in
  both lists, with `first_edge`, `next_edge`, `neighbors_directed` and `edges_directed` over a `Direction`.
- **Searches**: `bfs` and `dfs` in the order of the crate's `Bfs` and `Dfs`, and `has_path_connecting`.
- **Orders and paths**: `toposort`, with the node of a cycle that the crate names, and `dijkstra` on weights of `u64`.
- **Components**: `connected_components`, with each edge taken both ways.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/petgraph-rattle.git
cd petgraph-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/petgraph.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/petgraph.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "petgraph_rattle")
local_path_override(module_name = "petgraph_rattle", path = "../petgraph-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@petgraph_rattle//petgraph",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a graph as a
pair of lists: the weights of the nodes, and the edges, each a source, a target and a weight. A path is defined in
[`petgraph/specs`](petgraph/specs/Lib.antt) by two rules, so `bfs` says:

```
data Reach n edges a : ℕ → Type 0 where           -- v can be reached from a
  here : Reach n edges a a
  step : Reach n edges a u → Edge n edges u v → Reach n edges a v

ensures sound    { (k v : ℕ) → get_elem? result k ≡ Some v → Reach (length g.now.0) g.now.1 start v }
ensures complete { (v : ℕ) → Reach (length g.now.0) g.now.1 start v → In result v }
```

`dijkstra` says the same of costs: each distance is the cost of a path, capped at `u64::MAX`, and a path of cost `c`
to a node gives it a distance of at most `c`. `toposort` says that each node is in the order once, and that for each
edge `s → t` the index of `s` is below that of `t`.

```mermaid
flowchart LR
    src["<b>petgraph/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>petgraph/specs</b><br/>paths, costs, orders"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>petgraph/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new`, `with_capacity`, `node_count`, `edge_count`, `clear` | No nodes or edges; how many; none again |
| `add_node`, `add_edge` | The new index, and the lists with one more node or edge at the end; `add_edge` panics only if an end is not a node |
| `node_weight`, `edge_weight`, `edge_endpoints` | The weight or the two ends at an index, or `None` past the end |
| `node_weight_mut`, `edge_weight_mut` | The weight at an index to change in place, or `None` past the end; afterwards the graph has the new weight there, the same ends, and is otherwise the same |
| `neighbors` | The targets of the edges from a node, the newest edge first, as the crate gives them |
| `neighbors_directed`, `edges_directed` | The other ends, or the indices, of the edges out of or into a node, newest first |
| `first_edge`, `next_edge` | The newest edge out of or into a node, and the next older one, or `None` |
| `find_edge`, `contains_edge` | The newest edge from one node to the other, or `None`; whether there is one |
| `bfs`, `dfs` | Each node in the result can be reached from the start, and each one that can be reached is in it |
| `has_path_connecting` | `true` only if there is a path, and `false` only if there is none |
| `toposort` | An `Ok` order has each node once, and each edge goes from a node to a later one |
| `dijkstra` | One distance for each node: `None` or the capped cost of a path, and no path costs less |

`bfs`, `dfs` and `has_path_connecting` panic only if the start is not a node, and they end. `toposort` and `dijkstra`
are marked `#[partial]`: their answers are proved when they return, but not that they return. `dijkstra` panics only if
the start is not a node. `toposort` ends with a check of its order, and the proof is about that check. The crate's
search is kept in front of it, for its order and for the node that it names in a cycle.

[`example`](example) has a function `waiting_on` with the contract of `bfs` in the words of a build: the steps that
have to wait for one step. The tactic proves it from the contract of `bfs`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts and the definitions.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`petgraph/src`](petgraph/src), and the definitions in
  [`petgraph/specs`](petgraph/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library (here those of `Vec`), and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `petgraph` | 571 | 203 | 1,906 |

The graph and its accessors take few lines of proof. Most of the proofs are the searches: for `bfs`, the marks, the
order and the queue keep to each other, and each node before the head of the queue has each of its edges done; for
`dfs`, each edge from a visited node goes to a marked node or to one on the stack. The proofs of `dijkstra` carry a path
for each distance through every change, and once a pass over the edges changes nothing, no path is shorter.

## Design

**Storage.** The nodes are a `Vec<N>`, and the edges a `Vec<(usize, usize, E)>`, in the order in which they were
added. A `NodeIndex` and an `EdgeIndex` are indices into them, as in the crate.

```mermaid
flowchart LR
    subgraph nodes["nodes"]
        direction LR
        n0["0: fetch"] --- n1["1: build"] --- n2["2: test"]
    end
    subgraph edges["edges"]
        direction LR
        e0["0: 0 → 1, 5"] --- e1["1: 1 → 2, 9"] --- e2["2: 0 → 2, 20"]
    end
    classDef full fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class n0,n1,n2,e0,e1,e2 full
```

**Lists of edges.** As in the crate, each node keeps the newest edge out of it and the newest edge into it, and each
edge keeps the next older edge in both of these lists. A field invariant of `Graph` ties the lists to the edges: from
a node, the list holds exactly the edges with that node at their source, from the newest to the oldest, and the same
for the edges into it. With it, `neighbors` and `find_edge` read only the edges of one node, and the searches visit
each edge once.

```mermaid
flowchart LR
    n0(["node 0"]) -- "out" --> e2["edge 2: 0 → 2"]
    e2 -- "next out" --> e0["edge 0: 0 → 1"]
    e0 -- "next out" --> end0(["end"])
    classDef full fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class n0,e2,e0 full
```

**Shortest paths.** `dijkstra` runs Dijkstra's search with a binary heap of `(distance, node)`, and then passes over all
the edges until one pass lowers no distance. That pass is what makes the result provably shortest, and after Dijkstra's
search it finds nothing to change, so it costs one read of the edges. The proof of the heap's part is only that each
distance it sets is the cost of a path.

## API

| Group | Available |
|:--|:--|
| `Graph<N, E>` | `new`, `with_capacity`, `add_node`, `add_edge`, `node_count`, `edge_count`, `clear` |
| Reading it | `node_weight`, `edge_weight`, `edge_endpoints`, `neighbors`, `find_edge`, `contains_edge` |
| Its lists of edges | `neighbors_directed`, `edges_directed`, `first_edge`, `next_edge` |
| Changing weights | `node_weight_mut`, `edge_weight_mut` |
| `NodeIndex`, `EdgeIndex` | `new`, `index` |
| `Direction` | `Outgoing`, `Incoming` |
| `petgraph::algo` | `bfs`, `dfs`, `has_path_connecting`, `toposort`, `dijkstra`, `connected_components` |

`bfs` and `dfs` give a `Vec` of the nodes where the crate has the iterators `Bfs` and `Dfs`. `toposort` gives
`Err(node)` where the crate gives `Err(Cycle(node))`. `dijkstra` takes the weights of the edges as their costs and gives
a `Vec<Option<u64>>`, one for each node, where the crate takes a closure and gives a `HashMap` of the nodes reached.

### What is missing

- Undirected graphs, `StableGraph`, `GraphMap`, `MatrixGraph` and `Csr`.
- Removing nodes and edges, the iterator `edges`, and the visitor traits that
  let the searches run on other graphs.
- A proof that `toposort` and `dijkstra` end, and that `toposort` gives `Err` only for a cycle.
- `DfsPostOrder`, `Topo`, `astar`, `bellman_ford`, `floyd_warshall`, `kosaraju_scc`, `tarjan_scc`, `is_cyclic_directed`,
  `min_spanning_tree`, isomorphism, matching, flows and the rest of `algo`.
- A cost other than `u64` for `dijkstra`, and its `goal`. `serde`, `rayon` and the `dot` output.

## Use it with an AI model

[`skills/petgraph-rattle`](skills/petgraph-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/petgraph-rattle
/plugin install petgraph-rattle@petgraph-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/petgraph-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the steps of a build in a Graph, and prove that each step my function returns can be reached from the first.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`petgraph/src`](petgraph/src) | The code, with its contracts |
| [`petgraph/specs`](petgraph/specs) | The definitions of paths, costs and orders |
| [`petgraph/proofs`](petgraph/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 29,920 cases, and compares each with what the Rust crate 0.8.3 gave, on a directed
`Graph<u32, u64>`. They are 600 rounds, and each round builds a graph of up to a few dozen nodes with 20 to 80 random
steps, calling every function above on it as it grows. The lists of edges are read in both directions, and at nodes and
edges past the end, and `next_edge` walks each list it reads to its end. A third of the rounds add edges only forward,
so that `toposort` finds an order; a third add few edges, so that the graph falls apart into components; and a third
add any edge, with loops and edges twice. The results of `bfs`, `dfs`, `toposort` and `dijkstra` are compared in full,
so the tests also check the orders that the proofs say nothing about, and the node that `toposort` names in a cycle.

<details>
<summary><b>Seventeen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the graph:
  - `add_node` gives the index after the new node
  - `add_edge` swaps the two ends
  - `node_weight` reads one past the last node
  - `edge_endpoints` gives the target twice
  - `neighbors` drops the oldest neighbor
  - `find_edge` ignores the target
- in the lists of edges at each node:
  - `first_edge` gives the index after the edge
  - `next_edge` gives the index after the edge
  - `next_edge` lets an index one past the last edge through
  - `Outgoing` reads the lists of incoming edges
  - `find_edge` also stops at an edge back to the source
- in the searches:
  - `bfs` skips every other node of its queue
  - `dfs` never looks at edge 0
  - `has_path_connecting` says yes when the search found nothing
- in the orders and paths:
  - `toposort` lets an edge go backward in its check
  - Dijkstra's relaxation keeps the longer of two distances
  - the capped sum of a distance and a weight caps at 0

The first twelve were planted in the first version, where the searches read all the edges for each node; the code of
`neighbors`, `find_edge`, `bfs` and `dfs` has changed since. The last five were planted in the lists of edges. Each was
refused because a contract was no longer proved, or because a proof failed at values that the log shows.
Sixteen more were refused too, in `neighbors`, `neighbors_directed`, `head`, `add_edge`, `bfs`, `dfs`, `toposort` and
`dijkstra`, but there the log shows only
that a proof no longer fitted the changed code, with no value that breaks a contract, so they aren't counted. The
sources without the bugs build again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `petgraph` 0.8.3 on a `Graph<u32, u64>`, compiled by rustc 1.97 with
LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `add_edge`, per edge, 300 nodes and 1,200 edges | 7.77 ns | **5.31 ns** | 5.35 ns |
| `bfs` from node 0 | 1,551 ns | 1,485 ns | **1,392 ns** |
| `dfs` from node 0 | 1,784 ns | 1,434 ns | **1,314 ns** |
| `toposort` | 19,743 ns | **14,212 ns** | 15,848 ns |
| `dijkstra` from node 0 | 9,437 ns | **9,191 ns** | 9,572 ns |
| `add_edge`, per edge, 100,000 nodes and 400,000 edges | 39.9 ns | 14.6 ns | **14.5 ns** |
| `bfs` from node 0 | **14.7 ms** | 28.6 ms | 26.8 ms |
| `dfs` from node 0 | **16.6 ms** | 19.1 ms | 18.9 ms |
| `toposort` | **44.1 ms** | 46.5 ms | 44.3 ms |
| `dijkstra` from node 0 | **48.7 ms** | 50.0 ms | 50.3 ms |

These are the best of three runs, of 20 rounds each on the small graph and 3 on the large one, on a shared cloud
machine (Intel Xeon at 2.2 GHz) that others were using at the time, so small differences mean little. On the large
graph each edge goes from a node to one of the 64 after it, so that a search from node 0 reaches 97,905 nodes. The
searches here return a `Vec`, where the crate's `Bfs` and `Dfs` are iterators, and the Rust side collects them, which
may explain why `bfs` is faster here. `add_edge` is slower because each one writes three vectors and checks two
bounds. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same graphs.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `petgraph` there.

### Why are `toposort` and `dijkstra` not proved to end?

Their searches push a node more than once, and a proof that they end needs a measure that this port doesn't have yet.
Each ends in the tests, and their answers are proved whenever they return.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //petgraph:petgraph.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/petgraph-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

petgraph-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface and the order of each search follow [`petgraph`](https://github.com/petgraph/petgraph) by bluss and
others, which is under the [MIT](licenses/petgraph/LICENSE-MIT) or [Apache-2.0](licenses/petgraph/LICENSE-APACHE)
license. Its code has no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
