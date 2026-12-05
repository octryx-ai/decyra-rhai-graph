//! Comparison with reference values from networkx (tools/gen_reference.py), tolerance 1e-6.

use rhai::{Array, Dynamic, Engine, Map, Scope};
use serde_json::Value;

const TOL: f64 = 1e-6;

fn engine() -> Engine {
    let mut e = Engine::new();
    decyra_rhai_graph::register(&mut e);
    e
}

fn to_dynamic(v: &Value) -> Dynamic {
    match v {
        Value::Null => Dynamic::UNIT,
        Value::Bool(b) => Dynamic::from_bool(*b),
        Value::Number(n) => match n.as_i64() {
            Some(i) => Dynamic::from_int(i),
            None => Dynamic::from_float(n.as_f64().unwrap()),
        },
        Value::String(s) => Dynamic::from(s.clone()),
        Value::Array(a) => Dynamic::from_array(a.iter().map(to_dynamic).collect()),
        Value::Object(o) => {
            let m: Map = o.iter().map(|(k, v)| (k.into(), to_dynamic(v))).collect();
            Dynamic::from_map(m)
        }
    }
}

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/reference.json"
    ))
    .unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    v["cases"].as_array().unwrap().clone()
}

const BUILD: &str = r#"
    let g = if directed { digraph() } else { graph() };
    for n in nodes { g.add_node(n); }
    for e in edges { g.add_edge(e[0], e[1], e[2]); }
"#;

fn eval<T: Clone + 'static>(case: &Value, expr: &str) -> T {
    let mut scope = Scope::new();
    scope.push("directed", case["directed"].as_bool().unwrap());
    scope.push("nodes", to_dynamic(&case["nodes"]).cast::<Array>());
    scope.push("edges", to_dynamic(&case["edges"]).cast::<Array>());
    let script = format!("{BUILD}\n{expr}");
    engine()
        .eval_with_scope::<T>(&mut scope, &script)
        .unwrap_or_else(|e| panic!("{}: {expr}: {e}", case["name"]))
}

fn assert_scores(case: &Value, expr: &str, key: &str) {
    let got: Map = eval(case, expr);
    let want = case[key].as_object().unwrap();
    assert_eq!(got.len(), want.len(), "{} {key}: count", case["name"]);
    for (node, w) in want {
        let g = got
            .get(node.as_str())
            .unwrap_or_else(|| panic!("{} {key}: node {node} is missing", case["name"]));
        let g = g.as_float().unwrap();
        let w = w.as_f64().unwrap();
        assert!(
            (g - w).abs() < TOL,
            "{} {key}[{node}]: {g} != {w}",
            case["name"]
        );
    }
}

#[test]
fn pagerank_matches_networkx() {
    for c in cases() {
        assert_scores(&c, "g.pagerank()", "pagerank");
    }
}

#[test]
fn betweenness_matches_networkx() {
    for c in cases() {
        assert_scores(&c, "g.betweenness()", "betweenness");
        assert_scores(&c, "g.betweenness(false)", "betweenness_raw");
    }
}

#[test]
fn closeness_matches_networkx() {
    for c in cases() {
        assert_scores(&c, "g.closeness()", "closeness");
    }
}

#[test]
fn clustering_and_triangles_match_networkx() {
    for c in cases() {
        let clustering: Map = eval(
            &c,
            "let m = #{}; for n in g.nodes() { m[`${n}`] = g.clustering_coefficient(n); } m",
        );
        let want = c["clustering"].as_object().unwrap();
        for (node, w) in want {
            let g = clustering[node.as_str()].as_float().unwrap();
            assert!(
                (g - w.as_f64().unwrap()).abs() < TOL,
                "{} clustering[{node}]",
                c["name"]
            );
        }
        let avg: f64 = eval(&c, "g.average_clustering()");
        assert!(
            (avg - c["average_clustering"].as_f64().unwrap()).abs() < TOL,
            "{} avg clustering",
            c["name"]
        );

        let tri: Map = eval(
            &c,
            "let m = #{}; for n in g.nodes() { m[`${n}`] = g.triangle_count(n); } m",
        );
        for (node, w) in c["triangles"].as_object().unwrap() {
            assert_eq!(
                tri[node.as_str()].as_int().unwrap() as f64,
                w.as_f64().unwrap(),
                "{} triangles[{node}]",
                c["name"]
            );
        }
        let total: i64 = eval(&c, "g.triangle_count()");
        assert_eq!(
            total,
            c["triangle_total"].as_i64().unwrap(),
            "{} triangle_total",
            c["name"]
        );
    }
}

#[test]
fn structure_matches_networkx() {
    for c in cases() {
        let comps: i64 = eval(&c, "g.connected_components().len()");
        assert_eq!(
            comps,
            c["component_count"].as_i64().unwrap(),
            "{} components",
            c["name"]
        );
        let cyc: bool = eval(&c, "g.has_cycle()");
        assert_eq!(
            cyc,
            c["has_cycle"].as_bool().unwrap(),
            "{} has_cycle",
            c["name"]
        );
    }
}

#[test]
fn shortest_paths_match_networkx() {
    for c in cases() {
        for entry in c["hops"].as_array().unwrap() {
            let (a, b) = (&entry[0], &entry[1]);
            let got: Dynamic = eval(&c, &format!("g.shortest_path_length({a}, {b})"));
            match entry[2].as_i64() {
                Some(h) => {
                    assert_eq!(got.as_int().unwrap(), h, "{} hops {a}->{b}", c["name"]);
                    let path: Array = eval(&c, &format!("g.shortest_path({a}, {b})"));
                    assert_eq!(path.len() as i64, h + 1, "{} path {a}->{b}", c["name"]);
                    let reach: bool = eval(&c, &format!("g.path_exists({a}, {b}, {h})"));
                    assert!(reach);
                    if h > 0 {
                        let short: bool = eval(&c, &format!("g.path_exists({a}, {b}, {})", h - 1));
                        assert!(!short, "{} path_exists max_hops {a}->{b}", c["name"]);
                    }
                }
                None => {
                    assert!(got.is_unit(), "{} hops {a}->{b} should be ()", c["name"]);
                    let reach: bool = eval(&c, &format!("g.path_exists({a}, {b})"));
                    assert!(!reach);
                }
            }
        }
        for entry in c["dijkstra"].as_array().unwrap() {
            let (a, b) = (&entry[0], &entry[1]);
            let got: Dynamic = eval(&c, &format!("g.weighted_shortest_path_length({a}, {b})"));
            match entry[2].as_f64() {
                Some(d) => assert!(
                    (got.as_float().unwrap() - d).abs() < TOL,
                    "{} dijkstra {a}->{b}",
                    c["name"]
                ),
                None => assert!(got.is_unit()),
            }
        }
    }
}
