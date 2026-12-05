# decyra-rhai-graph

Graph functions for the [Rhai](https://rhai.rs) scripting language. The library covers the general-purpose graph algorithms that the Calculation Unit offers in its graph category. Business logic such as risk propagation or anomaly scores is deliberately left out; it belongs in the Rhai script.

- Built on: [petgraph](https://crates.io/crates/petgraph) 0.8 (paths, cycles) and [rustworkx-core](https://crates.io/crates/rustworkx-core) 0.18 (betweenness, closeness). rustworkx-core is itself built on petgraph 0.8, so the two fit together.
- PageRank, triangles and clustering are implemented following the networkx definitions.
- All metrics are checked against networkx 3.2.1 (tolerance 1e-6, see `tests/reference.rs`).

## Integration

```rust
let mut engine = rhai::Engine::new();
decyra_rhai_graph::register(&mut engine);                // register everything globally
// or as a package:
use rhai::packages::Package;
engine.register_global_module(decyra_rhai_graph::DecyraGraphPackage::new().as_shared_module());
// or as a module:
engine.register_global_module(decyra_rhai_graph::module());
```

The library can simply be registered alongside rhai-sci (and later decyra-rhai-math). There are no name clashes, because every function here expects a `Graph` as its first argument.

```rust
engine.register_global_module(rhai_sci::SciPackage::new().as_shared_module());
decyra_rhai_graph::register(&mut engine);
```

## Data model

- **Graph**: directed (`digraph`) or undirected (`graph`).
- **Node IDs**: integers or strings, which may be mixed. Floating-point numbers are not allowed as IDs.
- **Edges**: numeric weight, default 1.0. If an edge is added more than once, the **weights are summed**. There are no multi-edges.
- **Per-node results** (PageRank etc.) are returned as a map. The keys are the node IDs **as strings**, e.g. `pr["c1"]` or `pr["42"]`.

## Functions

Every function works as a call (`pagerank(g)`) and as a method (`g.pagerank()`). `node` and `a`/`b` are node IDs.

### Construction and modification

| Signature | Result |
|---|---|
| `graph()` / `digraph()` | empty graph |
| `graph(edges)` / `digraph(edges)` | edge as `[a, b]`, `[a, b, w]` or `#{from, to, weight}` |
| `graph_from_records(records, from_field, to_field[, weight_field])` | undirected, from maps; records with a missing or `()` endpoint are skipped |
| `digraph_from_records(records, from_field, to_field[, weight_field])` | the same, directed |
| `add_node(g, node)` | `true` if the node was new |
| `add_edge(g, a, b[, w])` | creates missing nodes |
| `remove_edge(g, a, b)` | `true` if the edge existed; the nodes are kept |

### Queries

| Signature | Result |
|---|---|
| `is_directed(g)`, `node_count(g)`, `edge_count(g)` | bool / int |
| `nodes(g)` | nodes in insertion order |
| `edges(g)` | array of `#{from, to, weight}` |
| `has_node(g, node)`, `has_edge(g, a, b)` | bool |
| `edge_weight(g, a, b)` | float or `()` |
| `degree(g, node)` | directed: in + out; undirected: a self-loop counts twice (like networkx) |
| `in_degree(g, node)`, `out_degree(g, node)` | undirected = `degree` |
| `neighbors(g, node)` | directed: successors |
| `predecessors(g, node)` | directed: predecessors |
| `common_neighbors(g, a, b)` | common neighbours, direction ignored |
| `neighborhood(g, node, k)` | all nodes within k hops, excluding the start node |

### Paths

| Signature | Result |
|---|---|
| `path_exists(g, a, b[, max_hops])` | bool |
| `shortest_path(g, a, b)` | node list (by number of edges) or `()` |
| `shortest_path_length(g, a, b)` | hops (int) or `()` |
| `weighted_shortest_path(g, a, b)` | node list (Dijkstra) or `()` |
| `weighted_shortest_path_length(g, a, b)` | sum of the weights or `()`; negative weights cause an error |

Directed graphs follow the edge direction.

### Structure

| Signature | Result |
|---|---|
| `connected_components(g)` | array of node lists; directed: weakly connected |
| `component_of(g, node)`, `component_size(g, node)` | the node's component / its size |
| `has_cycle(g)` | directed: directed cycle; undirected: cycle or self-loop |
| `triangle_count(g)` / `triangle_count(g, node)` | number of triangles in total / at the node (undirected view) |
| `clustering_coefficient(g, node)` | local coefficient (undirected view, unweighted) |
| `average_clustering(g)` | average, or `()` for an empty graph |

### Centrality (map node → value)

| Signature | Result |
|---|---|
| `pagerank(g[, damping[, max_iter]])` | weighted, damping default 0.85, max_iter default 1000; error if it does not converge |
| `betweenness(g[, normalized])` | unweighted, normalised by default |
| `closeness(g)` | unweighted, with Wasserman-Faust correction; directed graphs use incoming paths (like networkx) |

## Null rule

| Situation | Behaviour |
|---|---|
| `()` instead of a graph (also for `graph(())`, `graph_from_records((), …)`) | result is `()` |
| `()` as node ID | error: "node ID must not be ()" |
| Unknown node | `()`; for existence checks (`has_node`, `has_edge`, `path_exists`, `remove_edge`) `false` |
| No path between known nodes | `()` |
| Invalid parameter (damping outside (0, 1), negative hops, negative weight for Dijkstra or PageRank, wrong type) | error with message |

The Rhai operator `??` can be used to set a fallback value: `g.shortest_path_length(a, b) ?? -1`.

## Example

```sh
cargo run --example run -- examples/fraud_ring.rhai
```

## Tests

```sh
cargo test
```

- `tests/behavior.rs`: interface, null rule, error cases.
- `tests/reference.rs`: PageRank, betweenness, closeness, clustering, triangles, components, cycles, hops and Dijkstra compared with networkx on four graphs (karate club, random directed graph, weighted undirected and weighted directed graph).
- To regenerate the reference values (Python with networkx): `python tools/gen_reference.py tests/fixtures/reference.json`

## Limitations

- Betweenness and closeness are unweighted. rustworkx-core offers weighted variants, but they are not wired up yet.
- Clustering and triangles are computed on the undirected view. The directed variant from networkx is not implemented.
- Nodes cannot be removed, only edges.
- Algorithms rebuild the adjacency lists on every call. For graphs of up to a few tens of thousands of edges this is not a problem; for very large graphs, caching should be added.

## Dependency licenses

All runtime dependencies are licensed under Apache, MIT, BSD, ISC, Zlib or Unicode-3.0. Exceptions:

| Crate | License | Pulled in by | Decision |
|---|---|---|---|
| `priority-queue` 2.7.0 | LGPL-3.0-or-later OR MPL-2.0 | via rustworkx-core | Exception for this crate only, under **MPL-2.0** (decision by Luca, 2026-12-01). rustworkx-core stays. |
| `smartstring` 1.0.1 | MPL-2.0+ | via rhai | Comes with Rhai itself |
| `tiny-keccak` 2.0.2 | CC0-1.0 | via rhai → ahash → const-random (build time only) | Comes with Rhai itself |

## License

Apache License 2.0, see [LICENSE](LICENSE).
