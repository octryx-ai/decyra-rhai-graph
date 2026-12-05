//! Rhai-Schnittstelle: alle Funktionen sind auch als Methoden nutzbar (`g.pagerank()`).

use rhai::plugin::*;
use rhai::{Array, Dynamic, Map, FLOAT, INT};

use crate::algo;
use crate::model::{err, Graph, Key, RhaiResult};

pub fn key_list(g: &Graph, idx: &[usize]) -> Array {
    idx.iter().map(|&i| g.keys[i].to_dynamic()).collect()
}

pub fn score_map(g: &Graph, scores: &[FLOAT]) -> Map {
    g.keys
        .iter()
        .zip(scores)
        .map(|(k, s)| (k.to_string().into(), Dynamic::from_float(*s)))
        .collect()
}

pub fn lookup(g: &Graph, node: &Dynamic, what: &str) -> RhaiResult<Option<usize>> {
    let key = Key::from_dynamic(node, what)?;
    Ok(g.idx(&key))
}

pub fn hops(value: INT, what: &str) -> RhaiResult<usize> {
    if value < 0 {
        return err(format!("{what}: Anzahl Hops muss >= 0 sein, ist {value}"));
    }
    Ok(value as usize)
}

pub fn path_exists_impl(
    g: &Graph,
    from: Dynamic,
    to: Dynamic,
    max: Option<usize>,
) -> RhaiResult<bool> {
    let (Some(a), Some(b)) = (
        lookup(g, &from, "path_exists")?,
        lookup(g, &to, "path_exists")?,
    ) else {
        return Ok(false);
    };
    Ok(algo::bfs_hops(g, a, max).0[b].is_some())
}

#[export_module]
pub mod graph_api {
    use super::{hops, key_list, lookup, path_exists_impl, score_map};
    use crate::algo;
    use crate::model::{err, weight_from_dynamic, Key, RhaiResult};
    use rhai::{Array, Dynamic, Map, FLOAT, INT};

    pub type Graph = crate::model::Graph;

    // ---------- Erzeugen ----------

    /// Leerer ungerichteter Graph.
    #[rhai_fn(name = "graph")]
    pub fn graph_empty() -> Graph {
        Graph::new(false)
    }
    /// Ungerichteter Graph aus Kanten: `[a, b]`, `[a, b, w]` oder `#{from, to, weight}`.
    #[rhai_fn(name = "graph", return_raw)]
    pub fn graph_from_edges(edges: Array) -> RhaiResult<Graph> {
        Graph::from_edges(&edges, false)
    }
    /// Leerer gerichteter Graph.
    #[rhai_fn(name = "digraph")]
    pub fn digraph_empty() -> Graph {
        Graph::new(true)
    }
    /// Gerichteter Graph aus Kanten.
    #[rhai_fn(name = "digraph", return_raw)]
    pub fn digraph_from_edges(edges: Array) -> RhaiResult<Graph> {
        Graph::from_edges(&edges, true)
    }
    /// Ungerichteter Graph aus Datensaetzen (Maps).
    #[rhai_fn(name = "graph_from_records", return_raw)]
    pub fn graph_from_records(records: Array, from: &str, to: &str) -> RhaiResult<Graph> {
        Graph::from_records(&records, from, to, None, false)
    }
    #[rhai_fn(name = "graph_from_records", return_raw)]
    pub fn graph_from_records_w(
        records: Array,
        from: &str,
        to: &str,
        weight: &str,
    ) -> RhaiResult<Graph> {
        Graph::from_records(&records, from, to, Some(weight), false)
    }
    /// Gerichteter Graph aus Datensaetzen (Maps).
    #[rhai_fn(name = "digraph_from_records", return_raw)]
    pub fn digraph_from_records(records: Array, from: &str, to: &str) -> RhaiResult<Graph> {
        Graph::from_records(&records, from, to, None, true)
    }
    #[rhai_fn(name = "digraph_from_records", return_raw)]
    pub fn digraph_from_records_w(
        records: Array,
        from: &str,
        to: &str,
        weight: &str,
    ) -> RhaiResult<Graph> {
        Graph::from_records(&records, from, to, Some(weight), true)
    }

    // ---------- Veraendern ----------

    /// Knoten hinzufuegen; true, wenn er neu war.
    #[rhai_fn(return_raw)]
    pub fn add_node(g: &mut Graph, node: Dynamic) -> RhaiResult<bool> {
        let key = Key::from_dynamic(&node, "add_node")?;
        Ok(g.ensure_node(key).1)
    }
    /// Kante (Gewicht 1.0) hinzufuegen; existiert sie, wird das Gewicht addiert.
    #[rhai_fn(name = "add_edge", return_raw)]
    pub fn add_edge(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<()> {
        let a = Key::from_dynamic(&from, "add_edge")?;
        let b = Key::from_dynamic(&to, "add_edge")?;
        g.add_edge(a, b, 1.0);
        Ok(())
    }
    #[rhai_fn(name = "add_edge", return_raw)]
    pub fn add_edge_w(
        g: &mut Graph,
        from: Dynamic,
        to: Dynamic,
        weight: Dynamic,
    ) -> RhaiResult<()> {
        let a = Key::from_dynamic(&from, "add_edge")?;
        let b = Key::from_dynamic(&to, "add_edge")?;
        let w = weight_from_dynamic(&weight, "add_edge")?;
        g.add_edge(a, b, w);
        Ok(())
    }
    /// Kante entfernen; true, wenn sie existierte. Knoten bleiben erhalten.
    #[rhai_fn(return_raw)]
    pub fn remove_edge(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<bool> {
        let (Some(a), Some(b)) = (
            lookup(g, &from, "remove_edge")?,
            lookup(g, &to, "remove_edge")?,
        ) else {
            return Ok(false);
        };
        let k = g.edge_key(a, b);
        Ok(g.edges.remove(&k).is_some())
    }

    // ---------- Abfragen ----------

    #[rhai_fn(pure)]
    pub fn is_directed(g: &mut Graph) -> bool {
        g.directed
    }
    #[rhai_fn(pure)]
    pub fn node_count(g: &mut Graph) -> INT {
        g.node_count() as INT
    }
    #[rhai_fn(pure)]
    pub fn edge_count(g: &mut Graph) -> INT {
        g.edges.len() as INT
    }
    /// Alle Knoten in Einfuegereihenfolge.
    #[rhai_fn(pure)]
    pub fn nodes(g: &mut Graph) -> Array {
        g.keys.iter().map(Key::to_dynamic).collect()
    }
    /// Alle Kanten als `#{from, to, weight}`.
    #[rhai_fn(pure)]
    pub fn edges(g: &mut Graph) -> Array {
        g.edges
            .iter()
            .map(|(&(a, b), &w)| {
                let mut m = Map::new();
                m.insert("from".into(), g.keys[a].to_dynamic());
                m.insert("to".into(), g.keys[b].to_dynamic());
                m.insert("weight".into(), Dynamic::from_float(w));
                Dynamic::from_map(m)
            })
            .collect()
    }
    #[rhai_fn(pure, return_raw)]
    pub fn has_node(g: &mut Graph, node: Dynamic) -> RhaiResult<bool> {
        Ok(lookup(g, &node, "has_node")?.is_some())
    }
    #[rhai_fn(pure, return_raw)]
    pub fn has_edge(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<bool> {
        match (lookup(g, &from, "has_edge")?, lookup(g, &to, "has_edge")?) {
            (Some(a), Some(b)) => Ok(g.weight(a, b).is_some()),
            _ => Ok(false),
        }
    }
    /// Kantengewicht oder () wenn die Kante fehlt.
    #[rhai_fn(pure, return_raw)]
    pub fn edge_weight(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<Dynamic> {
        match (
            lookup(g, &from, "edge_weight")?,
            lookup(g, &to, "edge_weight")?,
        ) {
            (Some(a), Some(b)) => Ok(g.weight(a, b).map_or(Dynamic::UNIT, Dynamic::from_float)),
            _ => Ok(Dynamic::UNIT),
        }
    }
    /// Grad: gerichtet = ein + aus; ungerichtet = Anzahl Kanten (Schleife zaehlt doppelt).
    #[rhai_fn(pure, return_raw)]
    pub fn degree(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "degree")? else {
            return Ok(Dynamic::UNIT);
        };
        let d = g
            .edges
            .keys()
            .map(|&(a, b)| (a == i) as INT + (b == i) as INT)
            .sum::<INT>();
        Ok(Dynamic::from_int(d))
    }
    #[rhai_fn(pure, return_raw)]
    pub fn in_degree(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        if !g.directed {
            return degree(g, node);
        }
        let Some(i) = lookup(g, &node, "in_degree")? else {
            return Ok(Dynamic::UNIT);
        };
        Ok(Dynamic::from_int(
            g.edges.keys().filter(|&&(_, b)| b == i).count() as INT,
        ))
    }
    #[rhai_fn(pure, return_raw)]
    pub fn out_degree(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        if !g.directed {
            return degree(g, node);
        }
        let Some(i) = lookup(g, &node, "out_degree")? else {
            return Ok(Dynamic::UNIT);
        };
        Ok(Dynamic::from_int(
            g.edges.keys().filter(|&&(a, _)| a == i).count() as INT,
        ))
    }
    /// Nachbarn (gerichtet: Nachfolger).
    #[rhai_fn(pure, return_raw)]
    pub fn neighbors(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "neighbors")? else {
            return Ok(Dynamic::UNIT);
        };
        let adj = g.adjacency();
        let idx: Vec<usize> = adj.out[i].iter().map(|(v, _)| *v).collect();
        Ok(Dynamic::from_array(key_list(g, &idx)))
    }
    /// Vorgaenger (gerichtet); ungerichtet identisch mit neighbors.
    #[rhai_fn(pure, return_raw)]
    pub fn predecessors(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "predecessors")? else {
            return Ok(Dynamic::UNIT);
        };
        let adj = g.adjacency();
        let idx: Vec<usize> = adj.inc[i].iter().map(|(v, _)| *v).collect();
        Ok(Dynamic::from_array(key_list(g, &idx)))
    }
    /// Gemeinsame Nachbarn (Richtung ignoriert, ohne die beiden Knoten selbst).
    #[rhai_fn(pure, return_raw)]
    pub fn common_neighbors(g: &mut Graph, a: Dynamic, b: Dynamic) -> RhaiResult<Dynamic> {
        let (Some(a), Some(b)) = (
            lookup(g, &a, "common_neighbors")?,
            lookup(g, &b, "common_neighbors")?,
        ) else {
            return Ok(Dynamic::UNIT);
        };
        let sets = g.undirected_neighbor_sets();
        let idx: Vec<usize> = sets[a]
            .iter()
            .filter(|v| **v != a && **v != b && sets[b].binary_search(v).is_ok())
            .copied()
            .collect();
        Ok(Dynamic::from_array(key_list(g, &idx)))
    }
    /// Alle Knoten innerhalb von k Hops (ohne Startknoten), gerichtet ueber ausgehende Kanten.
    #[rhai_fn(pure, return_raw)]
    pub fn neighborhood(g: &mut Graph, node: Dynamic, k: INT) -> RhaiResult<Dynamic> {
        let k = hops(k, "neighborhood")?;
        let Some(i) = lookup(g, &node, "neighborhood")? else {
            return Ok(Dynamic::UNIT);
        };
        let (dist, _) = algo::bfs_hops(g, i, Some(k));
        let idx: Vec<usize> = (0..g.node_count())
            .filter(|&v| v != i && dist[v].is_some())
            .collect();
        Ok(Dynamic::from_array(key_list(g, &idx)))
    }

    // ---------- Pfade ----------

    #[rhai_fn(name = "path_exists", pure, return_raw)]
    pub fn path_exists(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<bool> {
        path_exists_impl(g, from, to, None)
    }
    /// Pfad mit hoechstens max_hops Kanten?
    #[rhai_fn(name = "path_exists", pure, return_raw)]
    pub fn path_exists_hops(
        g: &mut Graph,
        from: Dynamic,
        to: Dynamic,
        max_hops: INT,
    ) -> RhaiResult<bool> {
        let m = hops(max_hops, "path_exists")?;
        path_exists_impl(g, from, to, Some(m))
    }
    /// Kuerzester Pfad nach Anzahl Kanten als Knotenliste, () wenn keiner existiert.
    #[rhai_fn(pure, return_raw)]
    pub fn shortest_path(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<Dynamic> {
        let (Some(a), Some(b)) = (
            lookup(g, &from, "shortest_path")?,
            lookup(g, &to, "shortest_path")?,
        ) else {
            return Ok(Dynamic::UNIT);
        };
        let (dist, parent) = algo::bfs_hops(g, a, None);
        if dist[b].is_none() {
            return Ok(Dynamic::UNIT);
        }
        Ok(Dynamic::from_array(key_list(
            g,
            &algo::path_from_parents(&parent, a, b),
        )))
    }
    /// Laenge des kuerzesten Pfads in Hops, () wenn keiner existiert.
    #[rhai_fn(pure, return_raw)]
    pub fn shortest_path_length(g: &mut Graph, from: Dynamic, to: Dynamic) -> RhaiResult<Dynamic> {
        let (Some(a), Some(b)) = (
            lookup(g, &from, "shortest_path_length")?,
            lookup(g, &to, "shortest_path_length")?,
        ) else {
            return Ok(Dynamic::UNIT);
        };
        Ok(algo::bfs_hops(g, a, None).0[b].map_or(Dynamic::UNIT, |d| Dynamic::from_int(d as INT)))
    }
    /// Gewichteter kuerzester Pfad (Dijkstra) als Knotenliste.
    #[rhai_fn(pure, return_raw)]
    pub fn weighted_shortest_path(
        g: &mut Graph,
        from: Dynamic,
        to: Dynamic,
    ) -> RhaiResult<Dynamic> {
        let (Some(a), Some(b)) = (
            lookup(g, &from, "weighted_shortest_path")?,
            lookup(g, &to, "weighted_shortest_path")?,
        ) else {
            return Ok(Dynamic::UNIT);
        };
        Ok(algo::dijkstra_path(g, a, b)?
            .map_or(Dynamic::UNIT, |(_, p)| Dynamic::from_array(key_list(g, &p))))
    }
    /// Summe der Gewichte auf dem gewichteten kuerzesten Pfad.
    #[rhai_fn(pure, return_raw)]
    pub fn weighted_shortest_path_length(
        g: &mut Graph,
        from: Dynamic,
        to: Dynamic,
    ) -> RhaiResult<Dynamic> {
        let (Some(a), Some(b)) = (
            lookup(g, &from, "weighted_shortest_path_length")?,
            lookup(g, &to, "weighted_shortest_path_length")?,
        ) else {
            return Ok(Dynamic::UNIT);
        };
        Ok(algo::dijkstra_path(g, a, b)?.map_or(Dynamic::UNIT, |(l, _)| Dynamic::from_float(l)))
    }

    // ---------- Struktur ----------

    /// Zusammenhangskomponenten (gerichtet: schwach zusammenhaengend).
    #[rhai_fn(pure)]
    pub fn connected_components(g: &mut Graph) -> Array {
        algo::components(g)
            .iter()
            .map(|c| Dynamic::from_array(key_list(g, c)))
            .collect()
    }
    #[rhai_fn(pure, return_raw)]
    pub fn component_of(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "component_of")? else {
            return Ok(Dynamic::UNIT);
        };
        let comps = algo::components(g);
        let c = comps
            .iter()
            .find(|c| c.contains(&i))
            .cloned()
            .unwrap_or_default();
        Ok(Dynamic::from_array(key_list(g, &c)))
    }
    #[rhai_fn(pure, return_raw)]
    pub fn component_size(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "component_size")? else {
            return Ok(Dynamic::UNIT);
        };
        let size = algo::components(g)
            .iter()
            .find(|c| c.contains(&i))
            .map_or(0, Vec::len);
        Ok(Dynamic::from_int(size as INT))
    }
    #[rhai_fn(pure)]
    pub fn has_cycle(g: &mut Graph) -> bool {
        algo::has_cycle(g)
    }
    /// Anzahl Dreiecke im Graphen (ungerichtete Sicht).
    #[rhai_fn(name = "triangle_count", pure)]
    pub fn triangle_count(g: &mut Graph) -> INT {
        (algo::triangles(g).iter().sum::<usize>() / 3) as INT
    }
    /// Anzahl Dreiecke, an denen der Knoten beteiligt ist.
    #[rhai_fn(name = "triangle_count", pure, return_raw)]
    pub fn triangle_count_node(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "triangle_count")? else {
            return Ok(Dynamic::UNIT);
        };
        Ok(Dynamic::from_int(algo::triangles(g)[i] as INT))
    }
    /// Lokaler Clustering-Koeffizient (ungerichtete Sicht).
    #[rhai_fn(pure, return_raw)]
    pub fn clustering_coefficient(g: &mut Graph, node: Dynamic) -> RhaiResult<Dynamic> {
        let Some(i) = lookup(g, &node, "clustering_coefficient")? else {
            return Ok(Dynamic::UNIT);
        };
        Ok(Dynamic::from_float(algo::clustering(g)[i]))
    }
    /// Durchschnittlicher Clustering-Koeffizient; () bei leerem Graphen.
    #[rhai_fn(pure)]
    pub fn average_clustering(g: &mut Graph) -> Dynamic {
        let c = algo::clustering(g);
        if c.is_empty() {
            return Dynamic::UNIT;
        }
        Dynamic::from_float(c.iter().sum::<FLOAT>() / c.len() as FLOAT)
    }

    // ---------- Zentralitaet ----------

    /// PageRank (damping 0.85) als Map Knoten → Wert.
    #[rhai_fn(name = "pagerank", pure, return_raw)]
    pub fn pagerank(g: &mut Graph) -> RhaiResult<Map> {
        Ok(score_map(g, &algo::pagerank(g, 0.85, 1000, 1e-12)?))
    }
    #[rhai_fn(name = "pagerank", pure, return_raw)]
    pub fn pagerank_d(g: &mut Graph, damping: FLOAT) -> RhaiResult<Map> {
        Ok(score_map(g, &algo::pagerank(g, damping, 1000, 1e-12)?))
    }
    #[rhai_fn(name = "pagerank", pure, return_raw)]
    pub fn pagerank_di(g: &mut Graph, damping: FLOAT, max_iter: INT) -> RhaiResult<Map> {
        if max_iter <= 0 {
            return err(format!("pagerank: max_iter muss > 0 sein, ist {max_iter}"));
        }
        Ok(score_map(
            g,
            &algo::pagerank(g, damping, max_iter as usize, 1e-12)?,
        ))
    }
    /// Betweenness-Zentralitaet (normalisiert, ungewichtet).
    #[rhai_fn(name = "betweenness", pure)]
    pub fn betweenness(g: &mut Graph) -> Map {
        score_map(g, &algo::betweenness(g, true))
    }
    #[rhai_fn(name = "betweenness", pure)]
    pub fn betweenness_n(g: &mut Graph, normalized: bool) -> Map {
        score_map(g, &algo::betweenness(g, normalized))
    }
    /// Closeness-Zentralitaet (ungewichtet, Wasserman-Faust); gerichtet ueber eingehende Pfade.
    #[rhai_fn(pure)]
    pub fn closeness(g: &mut Graph) -> Map {
        score_map(g, &algo::closeness(g))
    }

    // ---------- Ausgabe ----------

    #[rhai_fn(global, name = "to_string", pure)]
    pub fn to_string(g: &mut Graph) -> String {
        format!(
            "{}(nodes={}, edges={})",
            if g.directed { "DiGraph" } else { "Graph" },
            g.node_count(),
            g.edges.len()
        )
    }
    #[rhai_fn(global, name = "to_debug", pure)]
    pub fn to_debug(g: &mut Graph) -> String {
        to_string(g)
    }
}
