//! Verhalten der Rhai-Schnittstelle: Null-Regel, unbekannte Knoten, Fehler, Methoden-Syntax.

use rhai::{Array, Dynamic, Engine, Map};

fn engine() -> Engine {
    let mut e = Engine::new();
    decyra_rhai_graph::register(&mut e);
    e
}

fn eval<T: Clone + 'static>(script: &str) -> T {
    engine()
        .eval::<T>(script)
        .unwrap_or_else(|e| panic!("{script}: {e}"))
}

fn eval_err(script: &str) -> String {
    match engine().eval::<Dynamic>(script) {
        Ok(v) => panic!("{script}: Fehler erwartet, bekam {v:?}"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn package_and_module_both_work() {
    use rhai::packages::Package;
    let mut e = Engine::new();
    e.register_global_module(decyra_rhai_graph::DecyraGraphPackage::new().as_shared_module());
    assert_eq!(e.eval::<i64>("graph([[1,2]]).edge_count()").unwrap(), 1);
    let mut e = Engine::new();
    e.register_global_module(decyra_rhai_graph::module());
    assert_eq!(e.eval::<i64>("edge_count(graph([[1,2]]))").unwrap(), 1);
}

#[test]
fn edge_formats_and_ids() {
    let n: i64 = eval(
        r#"let g = graph([[1, 2], ["a", "b", 2.5], #{from: "a", to: 1, weight: 3}]); g.node_count()"#,
    );
    assert_eq!(n, 4);
    let w: f64 = eval(r#"let g = graph([["a", "b", 2]]); g.edge_weight("b", "a")"#);
    assert_eq!(w, 2.0);
    assert_eq!(
        eval::<String>("to_string(digraph([[1,2]]))"),
        "DiGraph(nodes=2, edges=1)"
    );
}

#[test]
fn repeated_edges_sum_weights() {
    let w: f64 = eval("let g = graph([[1,2,1.5],[2,1,2]]); g.edge_weight(1,2)");
    assert_eq!(w, 3.5);
    assert_eq!(
        eval::<i64>("let g = graph([[1,2],[2,1]]); g.edge_count()"),
        1
    );
    assert_eq!(
        eval::<i64>("let g = digraph([[1,2],[2,1]]); g.edge_count()"),
        2
    );
}

#[test]
fn mutation_methods() {
    let script = r#"
        let g = digraph();
        let new1 = g.add_node("x");
        let new2 = g.add_node("x");
        g.add_edge("x", "y");
        g.add_edge("y", "z", 4);
        let removed = g.remove_edge("x", "y");
        let removed_again = g.remove_edge("x", "y");
        [new1, new2, removed, removed_again, g.node_count(), g.edge_count(), g.has_edge("y", "z"), g.has_edge("z", "y")]
    "#;
    let r: Array = eval(script);
    let r: Vec<String> = r.iter().map(|v| v.to_string()).collect();
    assert_eq!(
        r,
        ["true", "false", "true", "false", "3", "1", "true", "false"]
    );
}

#[test]
fn degrees_and_neighbors() {
    let r: Array = eval(
        r#"
        let g = digraph([[1,2],[1,3],[3,1],[4,1]]);
        [g.degree(1), g.in_degree(1), g.out_degree(1), g.neighbors(1), g.predecessors(1)]
    "#,
    );
    assert_eq!(r[0].as_int().unwrap(), 4);
    assert_eq!(r[1].as_int().unwrap(), 2);
    assert_eq!(r[2].as_int().unwrap(), 2);
    assert_eq!(r[3].clone().cast::<Array>().len(), 2);
    assert_eq!(r[4].clone().cast::<Array>().len(), 2);
    // ungerichtet: Schleife zaehlt doppelt (wie networkx)
    assert_eq!(eval::<i64>("graph([[1,1],[1,2]]).degree(1)"), 3);
}

#[test]
fn neighborhood_and_common_neighbors() {
    let n: Array = eval("let g = digraph([[1,2],[2,3],[3,4]]); g.neighborhood(1, 2)");
    assert_eq!(
        n.iter().map(|v| v.as_int().unwrap()).collect::<Vec<_>>(),
        [2, 3]
    );
    let c: Array = eval("let g = graph([[1,3],[2,3],[1,4],[2,4],[1,5]]); g.common_neighbors(1, 2)");
    assert_eq!(
        c.iter().map(|v| v.as_int().unwrap()).collect::<Vec<_>>(),
        [3, 4]
    );
}

#[test]
fn paths_directed() {
    assert!(eval::<bool>("digraph([[1,2],[2,3]]).path_exists(1,3)"));
    assert!(!eval::<bool>("digraph([[1,2],[2,3]]).path_exists(3,1)"));
    assert!(!eval::<bool>("digraph([[1,2],[2,3]]).path_exists(1,3,1)"));
    assert!(eval::<bool>("digraph([[1,2]]).path_exists(1,1,0)"));
    let p: Array = eval("digraph([[1,2],[2,3],[1,3,10]]).weighted_shortest_path(1,3)");
    assert_eq!(p.len(), 3);
    assert_eq!(
        eval::<f64>("digraph([[1,2],[2,3],[1,3,10]]).weighted_shortest_path_length(1,3)"),
        2.0
    );
}

#[test]
fn components() {
    let r: Array = eval("let g = graph([[1,2],[3,4],[4,5]]); g.add_node(9); [g.connected_components().len(), g.component_size(4), g.component_of(9).len()]");
    let r: Vec<i64> = r.iter().map(|v| v.as_int().unwrap()).collect();
    assert_eq!(r, [3, 3, 1]);
    assert!(eval::<bool>("digraph([[1,2],[2,3],[3,1]]).has_cycle()"));
    assert!(!eval::<bool>("digraph([[1,2],[2,3],[1,3]]).has_cycle()"));
    assert!(eval::<bool>("graph([[1,2],[2,3],[1,3]]).has_cycle()"));
}

#[test]
fn records() {
    let script = r#"
        let trx = [
            #{card: "c1", merchant: "m1", amount: 10},
            #{card: "c2", merchant: "m1", amount: 5},
            #{card: (), merchant: "m2", amount: 7},
            #{merchant: "m3"},
            #{card: "c1", merchant: "m1", amount: 2.5},
        ];
        let g = graph_from_records(trx, "card", "merchant", "amount");
        [g.node_count(), g.edge_count(), g.edge_weight("c1", "m1"), digraph_from_records(trx, "card", "merchant").is_directed()]
    "#;
    let r: Array = eval(script);
    assert_eq!(r[0].as_int().unwrap(), 3);
    assert_eq!(r[1].as_int().unwrap(), 1 + 1);
    assert_eq!(r[2].as_float().unwrap(), 12.5);
    assert!(r[3].as_bool().unwrap());
}

#[test]
fn unit_graph_returns_unit() {
    for s in [
        "pagerank(())",
        "().pagerank()",
        "().pagerank(0.9)",
        "().node_count()",
        "().degree(1)",
        "().path_exists(1, 2)",
        "().path_exists(1, 2, 3)",
        "().add_edge(1, 2, 3)",
        "graph(())",
        "graph_from_records((), \"a\", \"b\")",
    ] {
        assert!(eval::<Dynamic>(s).is_unit(), "{s} sollte () liefern");
    }
}

#[test]
fn unknown_node_returns_unit_or_false() {
    let g = "let g = graph([[1,2]]);";
    for s in [
        "g.degree(99)",
        "g.neighbors(99)",
        "g.shortest_path(1, 99)",
        "g.shortest_path_length(1,99)",
        "g.edge_weight(1,99)",
        "g.component_of(99)",
        "g.clustering_coefficient(99)",
        "g.neighborhood(99, 2)",
        "g.common_neighbors(1, 99)",
    ] {
        assert!(eval::<Dynamic>(&format!("{g} {s}")).is_unit(), "{s}");
    }
    for s in [
        "g.has_node(99)",
        "g.has_edge(1,99)",
        "g.path_exists(1,99)",
        "g.remove_edge(1,99)",
    ] {
        assert!(!eval::<bool>(&format!("{g} {s}")), "{s}");
    }
    // kein Pfad zwischen bekannten Knoten
    assert!(eval::<Dynamic>("let g = graph([[1,2],[3,4]]); g.shortest_path(1,3)").is_unit());
}

#[test]
fn unit_node_id_is_error() {
    for s in [
        "graph([[1, ()]])",
        "graph([[1,2]]).degree(())",
        "graph([[1,2]]).add_edge((), 2)",
        "graph([[1,2]]).path_exists(1, ())",
    ] {
        let e = eval_err(s);
        assert!(e.contains("Knoten-ID darf nicht ()"), "{s}: {e}");
    }
}

#[test]
fn invalid_parameters_are_errors() {
    assert!(eval_err("graph([[1,2]]).pagerank(1.0)").contains("damping"));
    assert!(eval_err("graph([[1,2]]).pagerank(0.0)").contains("damping"));
    assert!(eval_err("graph([[1,2]]).pagerank(0.85, 0)").contains("max_iter"));
    assert!(eval_err("graph([[1,2]]).neighborhood(1, -1)").contains("Hops"));
    assert!(eval_err("digraph([[1,2,-1]]).weighted_shortest_path(1,2)").contains("negative"));
    assert!(eval_err("graph([[1.5, 2]])").contains("Ganzzahl oder Text"));
    assert!(eval_err("graph([[1, 2, \"x\"]])").contains("Zahl"));
    assert!(eval_err("graph([[1]])").contains("Elemente"));
}

#[test]
fn empty_graph() {
    let m: Map = eval("graph().pagerank()");
    assert!(m.is_empty());
    assert!(eval::<Dynamic>("graph().average_clustering()").is_unit());
    assert_eq!(eval::<i64>("graph().triangle_count()"), 0);
}
