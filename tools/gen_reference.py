"""Generates reference values with networkx for the tests (tests/fixtures/reference.json).

Usage: python tools/gen_reference.py tests/fixtures/reference.json
"""
import json
import random
import sys

import networkx as nx


def scores(d):
    return {str(k): float(v) for k, v in d.items()}


def case(name, g, weighted=False):
    und = g.to_undirected() if g.is_directed() else g
    edges = [[u, v, float(w)] for u, v, w in g.edges(data="weight", default=1.0)]
    nodes = list(g.nodes())
    pairs = [(nodes[i], nodes[j]) for i in range(0, len(nodes), 3) for j in range(1, len(nodes), 4)]
    out = {
        "name": name,
        "directed": g.is_directed(),
        "nodes": nodes,
        "edges": edges,
        "pagerank": scores(nx.pagerank(g, alpha=0.85, max_iter=1000, tol=1e-12, weight="weight")),
        "betweenness": scores(nx.betweenness_centrality(g, normalized=True)),
        "betweenness_raw": scores(nx.betweenness_centrality(g, normalized=False)),
        "closeness": scores(nx.closeness_centrality(g)),
        "clustering": scores(nx.clustering(nx.Graph(und))),
        "average_clustering": nx.average_clustering(nx.Graph(und)),
        "triangles": scores(nx.triangles(nx.Graph(und))),
        "triangle_total": sum(nx.triangles(nx.Graph(und)).values()) // 3,
        "component_count": nx.number_weakly_connected_components(g) if g.is_directed() else nx.number_connected_components(g),
        "has_cycle": (not nx.is_directed_acyclic_graph(g)) if g.is_directed() else len(nx.cycle_basis(g)) > 0,
        "hops": [],
        "dijkstra": [],
    }
    for a, b in pairs:
        try:
            h = nx.shortest_path_length(g, a, b)
        except nx.NetworkXNoPath:
            h = None
        try:
            d = nx.dijkstra_path_length(g, a, b, weight="weight") if weighted else None
        except nx.NetworkXNoPath:
            d = None
        out["hops"].append([a, b, h])
        if weighted:
            out["dijkstra"].append([a, b, d])
    return out


def main(path):
    cases = []
    karate = nx.Graph()
    karate.add_edges_from(nx.karate_club_graph().edges())
    cases.append(case("karate", karate))

    dg = nx.gnp_random_graph(15, 0.18, seed=7, directed=True)
    cases.append(case("random_digraph", dg))

    rnd = random.Random(42)
    wg = nx.gnp_random_graph(20, 0.2, seed=3)
    for u, v in wg.edges():
        wg[u][v]["weight"] = round(rnd.uniform(0.5, 5.0), 3)
    cases.append(case("weighted_graph", wg, weighted=True))

    wdg = nx.gnp_random_graph(12, 0.25, seed=11, directed=True)
    for u, v in wdg.edges():
        wdg[u][v]["weight"] = round(rnd.uniform(0.5, 5.0), 3)
    cases.append(case("weighted_digraph", wdg, weighted=True))

    with open(path, "w") as f:
        json.dump({"networkx": nx.__version__, "cases": cases}, f, indent=1)


if __name__ == "__main__":
    main(sys.argv[1])
