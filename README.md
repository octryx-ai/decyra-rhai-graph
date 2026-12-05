# decyra-rhai-graph

Graph-Funktionen für die Skriptsprache [Rhai](https://rhai.rs). Die Bibliothek deckt die allgemeinen Graph-Algorithmen ab, die die Calculation Unit in ihrer Graph-Kategorie hat. Fachlogik wie Risikoweitergabe oder Anomalie-Scores ist bewusst nicht enthalten; sie gehört ins Rhai-Skript.

- Grundlage: [petgraph](https://crates.io/crates/petgraph) 0.8 (Pfade, Zyklen) und [rustworkx-core](https://crates.io/crates/rustworkx-core) 0.18 (Betweenness, Closeness). rustworkx-core baut selbst auf petgraph 0.8 auf, die beiden passen also zusammen.
- PageRank, Dreiecke und Clustering sind nach der Definition von networkx implementiert.
- Alle Kennzahlen sind gegen networkx 3.2.1 geprüft (Toleranz 1e-6, siehe `tests/reference.rs`).

## Einbinden

```rust
let mut engine = rhai::Engine::new();
decyra_rhai_graph::register(&mut engine);                // alles global registrieren
// oder als Paket:
use rhai::packages::Package;
engine.register_global_module(decyra_rhai_graph::DecyraGraphPackage::new().as_shared_module());
// oder als Modul:
engine.register_global_module(decyra_rhai_graph::module());
```

Neben rhai-sci (und später decyra-rhai-math) wird die Bibliothek einfach zusätzlich registriert. Es gibt keine Namenskonflikte, weil alle Funktionen hier einen `Graph` als erstes Argument erwarten.

```rust
engine.register_global_module(rhai_sci::SciPackage::new().as_shared_module());
decyra_rhai_graph::register(&mut engine);
```

## Datenmodell

- **Graph**: gerichtet (`digraph`) oder ungerichtet (`graph`).
- **Knoten-IDs**: Ganzzahlen oder Texte, gemischt erlaubt. Gleitkommazahlen sind als ID nicht erlaubt.
- **Kanten**: Gewicht als Zahl, Standard 1.0. Wird eine Kante mehrfach hinzugefügt, werden die **Gewichte addiert**. Mehrfachkanten gibt es nicht.
- **Ergebnisse pro Knoten** (PageRank usw.) kommen als Map zurück. Die Schlüssel sind die Knoten-IDs **als Text**, also `pr["c1"]` oder `pr["42"]`.

## Funktionen

Alle Funktionen funktionieren als Aufruf (`pagerank(g)`) und als Methode (`g.pagerank()`). `node` und `a`/`b` sind Knoten-IDs.

### Erzeugen und Verändern

| Signatur | Ergebnis |
|---|---|
| `graph()` / `digraph()` | leerer Graph |
| `graph(edges)` / `digraph(edges)` | Kante als `[a, b]`, `[a, b, w]` oder `#{from, to, weight}` |
| `graph_from_records(records, from_field, to_field[, weight_field])` | ungerichtet aus Maps; Datensätze mit fehlendem oder `()`-Endpunkt werden übersprungen |
| `digraph_from_records(records, from_field, to_field[, weight_field])` | dasselbe, gerichtet |
| `add_node(g, node)` | `true`, wenn der Knoten neu war |
| `add_edge(g, a, b[, w])` | legt fehlende Knoten an |
| `remove_edge(g, a, b)` | `true`, wenn die Kante existierte; die Knoten bleiben |

### Abfragen

| Signatur | Ergebnis |
|---|---|
| `is_directed(g)`, `node_count(g)`, `edge_count(g)` | bool / int |
| `nodes(g)` | Knoten in Einfügereihenfolge |
| `edges(g)` | Array von `#{from, to, weight}` |
| `has_node(g, node)`, `has_edge(g, a, b)` | bool |
| `edge_weight(g, a, b)` | float oder `()` |
| `degree(g, node)` | gerichtet: ein + aus; ungerichtet: Schleife zählt doppelt (wie networkx) |
| `in_degree(g, node)`, `out_degree(g, node)` | ungerichtet = `degree` |
| `neighbors(g, node)` | gerichtet: Nachfolger |
| `predecessors(g, node)` | gerichtet: Vorgänger |
| `common_neighbors(g, a, b)` | gemeinsame Nachbarn, Richtung ignoriert |
| `neighborhood(g, node, k)` | alle Knoten innerhalb von k Hops, ohne Startknoten |

### Pfade

| Signatur | Ergebnis |
|---|---|
| `path_exists(g, a, b[, max_hops])` | bool |
| `shortest_path(g, a, b)` | Knotenliste (nach Anzahl Kanten) oder `()` |
| `shortest_path_length(g, a, b)` | Hops (int) oder `()` |
| `weighted_shortest_path(g, a, b)` | Knotenliste (Dijkstra) oder `()` |
| `weighted_shortest_path_length(g, a, b)` | Summe der Gewichte oder `()`; negative Gewichte führen zu einem Fehler |

Gerichtete Graphen folgen der Kantenrichtung.

### Struktur

| Signatur | Ergebnis |
|---|---|
| `connected_components(g)` | Array von Knotenlisten; gerichtet: schwach zusammenhängend |
| `component_of(g, node)`, `component_size(g, node)` | Komponente des Knotens / deren Größe |
| `has_cycle(g)` | gerichtet: gerichteter Zyklus; ungerichtet: Zyklus oder Schleife |
| `triangle_count(g)` / `triangle_count(g, node)` | Anzahl Dreiecke gesamt / am Knoten (ungerichtete Sicht) |
| `clustering_coefficient(g, node)` | lokaler Koeffizient (ungerichtete Sicht, ungewichtet) |
| `average_clustering(g)` | Durchschnitt oder `()` bei leerem Graphen |

### Zentralität (Map Knoten → Wert)

| Signatur | Ergebnis |
|---|---|
| `pagerank(g[, damping[, max_iter]])` | gewichtet, damping Standard 0.85, max_iter Standard 1000; Fehler bei fehlender Konvergenz |
| `betweenness(g[, normalized])` | ungewichtet, Standard normalisiert |
| `closeness(g)` | ungewichtet, mit Wasserman-Faust-Korrektur; gerichtet über eingehende Pfade (wie networkx) |

## Null-Regel

| Situation | Verhalten |
|---|---|
| `()` statt Graph (auch bei `graph(())`, `graph_from_records((), …)`) | Ergebnis ist `()` |
| `()` als Knoten-ID | Fehler: „Knoten-ID darf nicht () sein“ |
| Unbekannter Knoten | `()`; bei Existenzprüfungen (`has_node`, `has_edge`, `path_exists`, `remove_edge`) `false` |
| Kein Pfad zwischen bekannten Knoten | `()` |
| Ungültiger Parameter (damping außerhalb von (0, 1), negative Hops, negatives Gewicht bei Dijkstra oder PageRank, falscher Typ) | Fehler mit Meldung |

Mit dem Rhai-Operator `??` lässt sich ein Ersatzwert setzen: `g.shortest_path_length(a, b) ?? -1`.

## Beispiel

```sh
cargo run --example run -- examples/fraud_ring.rhai
```

## Tests

```sh
cargo test
```

- `tests/behavior.rs`: Schnittstelle, Null-Regel, Fehlerfälle.
- `tests/reference.rs`: PageRank, Betweenness, Closeness, Clustering, Dreiecke, Komponenten, Zyklen, Hops und Dijkstra im Vergleich zu networkx auf vier Graphen (Karate-Club, zufälliger gerichteter Graph, gewichteter ungerichteter und gewichteter gerichteter Graph).
- Die Referenzwerte neu erzeugen (Python mit networkx): `python tools/gen_reference.py tests/fixtures/reference.json`

## Grenzen

- Betweenness und Closeness sind ungewichtet. Gewichtete Varianten bietet rustworkx-core, sie sind aber noch nicht angebunden.
- Clustering und Dreiecke rechnen auf der ungerichteten Sicht. Die gerichtete Variante von networkx ist nicht umgesetzt.
- Knoten lassen sich nicht entfernen, nur Kanten.
- Algorithmen erzeugen bei jedem Aufruf die Nachbarschaftslisten neu. Für Graphen bis zu einigen 10 000 Kanten ist das unkritisch; für sehr große Graphen sollte man ein Caching ergänzen.

## Lizenzen der Abhängigkeiten

Alle Laufzeit-Abhängigkeiten stehen unter Apache, MIT, BSD, ISC, Zlib oder Unicode-3.0. Ausnahmen:

| Crate | Lizenz | Herkunft | Entscheidung |
|---|---|---|---|
| `priority-queue` 2.7.0 | LGPL-3.0-or-later OR MPL-2.0 | über rustworkx-core | Ausnahme nur für dieses Crate, unter **MPL-2.0** (Entscheidung Luca, 2026-12-01). rustworkx-core bleibt. |
| `smartstring` 1.0.1 | MPL-2.0+ | über rhai | Kommt mit Rhai selbst |
| `tiny-keccak` 2.0.2 | CC0-1.0 | über rhai → ahash → const-random (nur zur Build-Zeit) | Kommt mit Rhai selbst |

## Lizenz

Apache License 2.0, siehe [LICENSE](LICENSE).
