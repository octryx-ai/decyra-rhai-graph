//! decyra-rhai-graph: Graph-Funktionen fuer Rhai auf Basis von petgraph und rustworkx-core.
//!
//! ```
//! let mut engine = rhai::Engine::new();
//! decyra_rhai_graph::register(&mut engine);
//! let n: i64 = engine.eval("let g = graph([[1, 2], [2, 3]]); g.node_count()").unwrap();
//! assert_eq!(n, 3);
//! ```

mod algo;
mod api;
mod model;

pub use model::Graph;

use rhai::{def_package, exported_module, Dynamic, Engine, Module, Shared};

/// Name und Stelligkeit aller Funktionen, deren erstes Argument ein Graph ist.
/// Fuer diese wird eine Variante mit `()` als erstem Argument registriert,
/// die `()` zurueckgibt (Null-Regel: fehlender Graph → fehlendes Ergebnis).
const GRAPH_FUNCTIONS: &[(&str, usize)] = &[
    ("graph", 1),
    ("digraph", 1),
    ("graph_from_records", 3),
    ("graph_from_records", 4),
    ("digraph_from_records", 3),
    ("digraph_from_records", 4),
    ("add_node", 2),
    ("add_edge", 3),
    ("add_edge", 4),
    ("remove_edge", 3),
    ("is_directed", 1),
    ("node_count", 1),
    ("edge_count", 1),
    ("nodes", 1),
    ("edges", 1),
    ("has_node", 2),
    ("has_edge", 3),
    ("edge_weight", 3),
    ("degree", 2),
    ("in_degree", 2),
    ("out_degree", 2),
    ("neighbors", 2),
    ("predecessors", 2),
    ("common_neighbors", 3),
    ("neighborhood", 3),
    ("path_exists", 3),
    ("path_exists", 4),
    ("shortest_path", 3),
    ("shortest_path_length", 3),
    ("weighted_shortest_path", 3),
    ("weighted_shortest_path_length", 3),
    ("connected_components", 1),
    ("component_of", 2),
    ("component_size", 2),
    ("has_cycle", 1),
    ("triangle_count", 1),
    ("triangle_count", 2),
    ("clustering_coefficient", 2),
    ("average_clustering", 1),
    ("pagerank", 1),
    ("pagerank", 2),
    ("pagerank", 3),
    ("betweenness", 1),
    ("betweenness", 2),
    ("closeness", 1),
];

fn register_unit_fallbacks(module: &mut Module) {
    type R = Result<Dynamic, Box<rhai::EvalAltResult>>;
    for &(name, arity) in GRAPH_FUNCTIONS {
        match arity {
            1 => {
                module.set_native_fn(name, |_: ()| -> R { Ok(Dynamic::UNIT) });
            }
            2 => {
                module.set_native_fn(name, |_: (), _: Dynamic| -> R { Ok(Dynamic::UNIT) });
            }
            3 => {
                module.set_native_fn(name, |_: (), _: Dynamic, _: Dynamic| -> R {
                    Ok(Dynamic::UNIT)
                });
            }
            4 => {
                module.set_native_fn(name, |_: (), _: Dynamic, _: Dynamic, _: Dynamic| -> R {
                    Ok(Dynamic::UNIT)
                });
            }
            _ => unreachable!("Stelligkeit {arity} nicht vorgesehen"),
        }
    }
}

fn build(module: &mut Module) {
    module.combine_flatten(exported_module!(api::graph_api));
    register_unit_fallbacks(module);
}

def_package! {
    /// Rhai-Paket mit allen Graph-Funktionen (`engine.register_global_module(DecyraGraphPackage::new().as_shared_module())`).
    pub DecyraGraphPackage(module) {
        build(module);
    }
}

/// Modul mit allen Graph-Funktionen.
pub fn module() -> Shared<Module> {
    let mut m = Module::new();
    build(&mut m);
    m.build_index();
    m.into()
}

/// Registriert alle Graph-Funktionen global in der Engine.
pub fn register(engine: &mut Engine) {
    engine.register_global_module(module());
}
