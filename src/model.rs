//! Graph-Datenmodell: Knoten-IDs, Kanten, Umwandlung aus und nach Rhai-Werten.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use rhai::{Array, Dynamic, EvalAltResult, Map, FLOAT, INT};

pub type RhaiResult<T> = Result<T, Box<EvalAltResult>>;

pub fn err<T>(msg: impl Into<String>) -> RhaiResult<T> {
    Err(msg.into().into())
}

/// Knoten-ID: Ganzzahl oder Text, so wie sie im Rhai-Skript angegeben wurde.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Key {
    Int(INT),
    Str(String),
}

impl Key {
    pub fn from_dynamic(value: &Dynamic, what: &str) -> RhaiResult<Key> {
        if value.is_unit() {
            return err(format!(
                "{what}: Knoten-ID darf nicht () sein (fehlender Wert)"
            ));
        }
        if let Ok(i) = value.as_int() {
            return Ok(Key::Int(i));
        }
        if value.is_string() {
            return Ok(Key::Str(value.clone().into_string().unwrap_or_default()));
        }
        if let Ok(c) = value.as_char() {
            return Ok(Key::Str(c.to_string()));
        }
        err(format!(
            "{what}: Knoten-ID muss Ganzzahl oder Text sein, nicht '{}'",
            value.type_name()
        ))
    }

    pub fn to_dynamic(&self) -> Dynamic {
        match self {
            Key::Int(i) => Dynamic::from_int(*i),
            Key::Str(s) => Dynamic::from(s.clone()),
        }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Key::Int(i) => write!(f, "{i}"),
            Key::Str(s) => write!(f, "{s}"),
        }
    }
}

pub fn weight_from_dynamic(value: &Dynamic, what: &str) -> RhaiResult<FLOAT> {
    let w = if let Ok(f) = value.as_float() {
        f
    } else if let Ok(i) = value.as_int() {
        i as FLOAT
    } else if value.is_unit() {
        return err(format!("{what}: Kantengewicht darf nicht () sein"));
    } else {
        return err(format!(
            "{what}: Kantengewicht muss eine Zahl sein, nicht '{}'",
            value.type_name()
        ));
    };
    if !w.is_finite() {
        return err(format!("{what}: Kantengewicht muss endlich sein, ist {w}"));
    }
    Ok(w)
}

/// Einfacher Graph (keine Mehrfachkanten). Wird eine Kante mehrfach
/// hinzugefuegt, werden die Gewichte addiert.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub directed: bool,
    pub keys: Vec<Key>,
    pub index: HashMap<Key, usize>,
    /// Ungerichtet: Schluessel normalisiert als (min, max).
    pub edges: BTreeMap<(usize, usize), FLOAT>,
}

/// Nachbarschaftslisten (ausgehend, eingehend) mit Gewichten.
pub struct Adjacency {
    pub out: Vec<Vec<(usize, FLOAT)>>,
    pub inc: Vec<Vec<(usize, FLOAT)>>,
}

impl Graph {
    pub fn new(directed: bool) -> Self {
        Graph {
            directed,
            ..Default::default()
        }
    }

    pub fn node_count(&self) -> usize {
        self.keys.len()
    }

    pub fn idx(&self, key: &Key) -> Option<usize> {
        self.index.get(key).copied()
    }

    pub fn ensure_node(&mut self, key: Key) -> (usize, bool) {
        if let Some(&i) = self.index.get(&key) {
            return (i, false);
        }
        let i = self.keys.len();
        self.keys.push(key.clone());
        self.index.insert(key, i);
        (i, true)
    }

    pub fn edge_key(&self, a: usize, b: usize) -> (usize, usize) {
        if self.directed || a <= b {
            (a, b)
        } else {
            (b, a)
        }
    }

    pub fn add_edge(&mut self, a: Key, b: Key, w: FLOAT) {
        let (ia, _) = self.ensure_node(a);
        let (ib, _) = self.ensure_node(b);
        let k = self.edge_key(ia, ib);
        *self.edges.entry(k).or_insert(0.0) += w;
    }

    pub fn weight(&self, a: usize, b: usize) -> Option<FLOAT> {
        self.edges.get(&self.edge_key(a, b)).copied()
    }

    pub fn adjacency(&self) -> Adjacency {
        let n = self.node_count();
        let mut out = vec![Vec::new(); n];
        let mut inc = vec![Vec::new(); n];
        for (&(a, b), &w) in &self.edges {
            out[a].push((b, w));
            inc[b].push((a, w));
            if !self.directed && a != b {
                out[b].push((a, w));
                inc[a].push((b, w));
            }
        }
        Adjacency { out, inc }
    }

    /// Ungerichtete Sicht ohne Schleifen: Nachbarmengen (sortiert, eindeutig).
    pub fn undirected_neighbor_sets(&self) -> Vec<Vec<usize>> {
        let n = self.node_count();
        let mut sets = vec![Vec::new(); n];
        for &(a, b) in self.edges.keys() {
            if a != b {
                sets[a].push(b);
                sets[b].push(a);
            }
        }
        for s in &mut sets {
            s.sort_unstable();
            s.dedup();
        }
        sets
    }

    /// Kante aus Rhai: [von, nach], [von, nach, gewicht] oder #{from, to, weight}.
    pub fn add_edge_dynamic(&mut self, edge: &Dynamic, pos: usize) -> RhaiResult<()> {
        let what = format!("Kante {pos}");
        if let Some(arr) = edge.clone().try_cast::<Array>() {
            if arr.len() < 2 || arr.len() > 3 {
                return err(format!(
                    "{what}: erwartet [von, nach] oder [von, nach, gewicht], hat {} Elemente",
                    arr.len()
                ));
            }
            let a = Key::from_dynamic(&arr[0], &what)?;
            let b = Key::from_dynamic(&arr[1], &what)?;
            let w = match arr.get(2) {
                Some(w) => weight_from_dynamic(w, &what)?,
                None => 1.0,
            };
            self.add_edge(a, b, w);
            return Ok(());
        }
        if let Some(map) = edge.clone().try_cast::<Map>() {
            let a = map
                .get("from")
                .ok_or_else(|| format!("{what}: Feld 'from' fehlt"))?;
            let b = map
                .get("to")
                .ok_or_else(|| format!("{what}: Feld 'to' fehlt"))?;
            let a = Key::from_dynamic(a, &what)?;
            let b = Key::from_dynamic(b, &what)?;
            let w = match map.get("weight") {
                Some(w) => weight_from_dynamic(w, &what)?,
                None => 1.0,
            };
            self.add_edge(a, b, w);
            return Ok(());
        }
        err(format!(
            "{what}: erwartet Array oder Map, nicht '{}'",
            edge.type_name()
        ))
    }

    pub fn from_edges(edges: &Array, directed: bool) -> RhaiResult<Graph> {
        let mut g = Graph::new(directed);
        for (i, e) in edges.iter().enumerate() {
            g.add_edge_dynamic(e, i)?;
        }
        Ok(g)
    }

    /// Graph aus Datensaetzen. Datensaetze, in denen von/nach fehlen oder () sind,
    /// werden uebersprungen (fehlende Daten erzeugen keine Kante).
    pub fn from_records(
        records: &Array,
        from_field: &str,
        to_field: &str,
        weight_field: Option<&str>,
        directed: bool,
    ) -> RhaiResult<Graph> {
        let mut g = Graph::new(directed);
        for (i, r) in records.iter().enumerate() {
            let what = format!("Datensatz {i}");
            let Some(map) = r.clone().try_cast::<Map>() else {
                return err(format!(
                    "{what}: erwartet Map, nicht '{}'",
                    r.type_name()
                ));
            };
            let (Some(a), Some(b)) = (map.get(from_field), map.get(to_field)) else {
                continue;
            };
            if a.is_unit() || b.is_unit() {
                continue;
            }
            let a = Key::from_dynamic(a, &what)?;
            let b = Key::from_dynamic(b, &what)?;
            let w = match weight_field.and_then(|f| map.get(f)) {
                Some(w) if !w.is_unit() => weight_from_dynamic(w, &what)?,
                _ => 1.0,
            };
            g.add_edge(a, b, w);
        }
        Ok(g)
    }
}
