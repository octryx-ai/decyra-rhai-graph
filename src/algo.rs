//! Graph algorithms on the internal model. Centralities via
//! rustworkx-core (on top of petgraph); PageRank, clustering and triangles
//! are implemented here following the networkx definitions.

use std::collections::VecDeque;

use petgraph::graph::NodeIndex;
use petgraph::{Directed, EdgeType, Undirected};
use rhai::FLOAT;

use crate::model::{err, Graph, RhaiResult};

/// Conversion to a petgraph graph; node index i == NodeIndex(i).
fn to_petgraph<Ty: EdgeType>(g: &Graph) -> petgraph::Graph<(), FLOAT, Ty> {
    let mut pg = petgraph::Graph::<(), FLOAT, Ty>::with_capacity(g.node_count(), g.edges.len());
    for _ in 0..g.node_count() {
        pg.add_node(());
    }
    for (&(a, b), &w) in &g.edges {
        pg.add_edge(NodeIndex::new(a), NodeIndex::new(b), w);
    }
    pg
}

/// BFS over outgoing edges; returns distances in hops (None = unreachable).
pub fn bfs_hops(
    g: &Graph,
    start: usize,
    max_hops: Option<usize>,
) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let adj = g.adjacency();
    let n = g.node_count();
    let mut dist = vec![None; n];
    let mut parent = vec![None; n];
    let mut queue = VecDeque::new();
    dist[start] = Some(0);
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        let du = dist[u].unwrap_or(0);
        if max_hops.is_some_and(|m| du >= m) {
            continue;
        }
        for &(v, _) in &adj.out[u] {
            if dist[v].is_none() {
                dist[v] = Some(du + 1);
                parent[v] = Some(u);
                queue.push_back(v);
            }
        }
    }
    (dist, parent)
}

pub fn path_from_parents(parent: &[Option<usize>], start: usize, end: usize) -> Vec<usize> {
    let mut path = vec![end];
    let mut cur = end;
    while cur != start {
        match parent[cur] {
            Some(p) => {
                path.push(p);
                cur = p;
            }
            None => break,
        }
    }
    path.reverse();
    path
}

fn check_non_negative(g: &Graph, what: &str) -> RhaiResult<()> {
    if let Some(w) = g.edges.values().find(|w| **w < 0.0) {
        return err(format!(
            "{what}: negative edge weights ({w}) are not allowed for Dijkstra"
        ));
    }
    Ok(())
}

/// Weighted shortest path (Dijkstra). Returns (length, path) or None.
pub fn dijkstra_path(g: &Graph, a: usize, b: usize) -> RhaiResult<Option<(FLOAT, Vec<usize>)>> {
    check_non_negative(g, "weighted_shortest_path")?;
    let res = if g.directed {
        let pg = to_petgraph::<Directed>(g);
        petgraph::algo::astar(
            &pg,
            NodeIndex::new(a),
            |n| n == NodeIndex::new(b),
            |e| *e.weight(),
            |_| 0.0,
        )
    } else {
        let pg = to_petgraph::<Undirected>(g);
        petgraph::algo::astar(
            &pg,
            NodeIndex::new(a),
            |n| n == NodeIndex::new(b),
            |e| *e.weight(),
            |_| 0.0,
        )
    };
    Ok(res.map(|(len, path)| (len, path.into_iter().map(|n| n.index()).collect())))
}

/// Weakly connected components, ordered by their first node.
pub fn components(g: &Graph) -> Vec<Vec<usize>> {
    let n = g.node_count();
    let sets = g.undirected_neighbor_sets();
    let mut seen = vec![false; n];
    let mut result = Vec::new();
    for s in 0..n {
        if seen[s] {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::from([s]);
        seen[s] = true;
        while let Some(u) = queue.pop_front() {
            comp.push(u);
            for &v in &sets[u] {
                if !seen[v] {
                    seen[v] = true;
                    queue.push_back(v);
                }
            }
        }
        comp.sort_unstable();
        result.push(comp);
    }
    result
}

pub fn has_cycle(g: &Graph) -> bool {
    if g.directed {
        petgraph::algo::is_cyclic_directed(&to_petgraph::<Directed>(g))
    } else {
        petgraph::algo::is_cyclic_undirected(&to_petgraph::<Undirected>(g))
    }
}

/// Triangles per node (undirected view, self-loops ignored), like networkx.triangles.
pub fn triangles(g: &Graph) -> Vec<usize> {
    let sets = g.undirected_neighbor_sets();
    (0..g.node_count())
        .map(|u| {
            let nb = &sets[u];
            let mut count = 0;
            for (i, &v) in nb.iter().enumerate() {
                for &w in &nb[i + 1..] {
                    if sets[v].binary_search(&w).is_ok() {
                        count += 1;
                    }
                }
            }
            count
        })
        .collect()
}

/// Local clustering coefficient (undirected, unweighted), like networkx.clustering.
pub fn clustering(g: &Graph) -> Vec<FLOAT> {
    let sets = g.undirected_neighbor_sets();
    let tri = triangles(g);
    (0..g.node_count())
        .map(|u| {
            let d = sets[u].len();
            if d < 2 {
                0.0
            } else {
                2.0 * tri[u] as FLOAT / (d * (d - 1)) as FLOAT
            }
        })
        .collect()
}

/// PageRank like networkx.pagerank (weighted, dangling nodes distributed uniformly).
pub fn pagerank(g: &Graph, damping: FLOAT, max_iter: usize, tol: FLOAT) -> RhaiResult<Vec<FLOAT>> {
    if !(damping > 0.0 && damping < 1.0) {
        return err(format!(
            "pagerank: damping must be in (0, 1), got {damping}"
        ));
    }
    if max_iter == 0 {
        return err("pagerank: max_iter must be > 0");
    }
    let n = g.node_count();
    if n == 0 {
        return Ok(Vec::new());
    }
    if let Some(w) = g.edges.values().find(|w| **w < 0.0) {
        return err(format!(
            "pagerank: negative edge weights ({w}) are not allowed"
        ));
    }
    let adj = g.adjacency();
    let out_sum: Vec<FLOAT> = adj
        .out
        .iter()
        .map(|o| o.iter().map(|(_, w)| w).sum())
        .collect();
    let nf = n as FLOAT;
    let mut x = vec![1.0 / nf; n];
    for _ in 0..max_iter {
        let dangling: FLOAT = (0..n).filter(|&i| out_sum[i] == 0.0).map(|i| x[i]).sum();
        let base = damping * dangling / nf + (1.0 - damping) / nf;
        let mut next = vec![base; n];
        for u in 0..n {
            if out_sum[u] == 0.0 {
                continue;
            }
            let share = damping * x[u] / out_sum[u];
            for &(v, w) in &adj.out[u] {
                next[v] += share * w;
            }
        }
        let delta: FLOAT = next.iter().zip(&x).map(|(a, b)| (a - b).abs()).sum();
        x = next;
        if delta < nf * tol {
            return Ok(x);
        }
    }
    err(format!(
        "pagerank: no convergence after {max_iter} iterations (increase max_iter)"
    ))
}

/// Betweenness centrality (unweighted) via rustworkx-core.
pub fn betweenness(g: &Graph, normalized: bool) -> Vec<FLOAT> {
    let res = if g.directed {
        rustworkx_core::centrality::betweenness_centrality(
            &to_petgraph::<Directed>(g),
            false,
            normalized,
            usize::MAX,
        )
    } else {
        rustworkx_core::centrality::betweenness_centrality(
            &to_petgraph::<Undirected>(g),
            false,
            normalized,
            usize::MAX,
        )
    };
    res.into_iter().map(|v| v.unwrap_or(0.0)).collect()
}

/// Closeness centrality (unweighted, Wasserman-Faust correction) via rustworkx-core.
pub fn closeness(g: &Graph) -> Vec<FLOAT> {
    let res = if g.directed {
        rustworkx_core::centrality::closeness_centrality(
            &to_petgraph::<Directed>(g),
            true,
            usize::MAX,
        )
    } else {
        rustworkx_core::centrality::closeness_centrality(
            &to_petgraph::<Undirected>(g),
            true,
            usize::MAX,
        )
    };
    res.into_iter().map(|v| v.unwrap_or(0.0)).collect()
}
