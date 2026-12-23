# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every method of `Graph` gives the result that its contract says.** A graph is a pair of lists, the weights of the
nodes and the edges, each edge a source, a target and a weight. The contracts are in [`petgraph/src`](petgraph/src),
and the words that they use are in [`petgraph/specs/Lib.antt`](petgraph/specs/Lib.antt).

**`bfs` and `dfs` find exactly the nodes that can be reached.** Each node in the result can be reached from the start
along edges, and each node that can be reached is in it. `has_path_connecting` says `true` only if there is a path, and
`false` only if there is none.

**An order from `toposort` is a topological order.** When it gives `Ok(order)`, the order has each of the graph's
nodes once, and for each edge from `s` to `t`, `s` comes before `t`.

**Distances from `dijkstra` are shortest.** Each distance is the cost of a path from the start, capped at `u64::MAX`,
and each path to a node costs at least the node's distance. A node with no distance can be reached by no path.

**They never panic, except where a contract says so.** `add_edge` panics if an end is not a node, and the searches
that take a start panic if it is not a node, as in the crate. A push onto `usize::MAX` nodes or edges panics too.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Do `toposort`, `dijkstra` and `connected_components` end? | They are `#[partial]`. The tests end, and nothing is proved |
| Does `toposort` give `Err` only for a cycle, and the crate's node? | The tests compare it with the crate's |
| Is the count of `connected_components` right? | The tests compare it with the crate's; nothing about it is proved |
| Are `bfs` and `dfs` in the crate's order? | The tests compare the orders; the proofs are about the set of nodes |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. The searches take time `nodes + edges`, and `dijkstra` adds a heap |
| Are the answers those of `petgraph`? | The tests compare them in many cases, on a directed `Graph<u32, u64>` |
| Can a program run out of memory or stack? | Nothing. That ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts**, and the words that they use: those of `petgraph/specs`, and lists, `get_elem?`, `set` and
  `replicate` of Rattle's library. A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
