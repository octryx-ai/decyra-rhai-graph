// Beispiel: Karten-Haendler-Netz aus Transaktionen, allgemeine Graph-Kennzahlen.
// Die Bewertung (was ist "verdaechtig") ist Fachlogik und steht bewusst im Skript.

let trx = [
    #{card: "c1", merchant: "m1", amount: 120.0},
    #{card: "c2", merchant: "m1", amount: 80.0},
    #{card: "c2", merchant: "m2", amount: 40.0},
    #{card: "c3", merchant: "m2", amount: 55.0},
    #{card: "c3", merchant: "m3", amount: 15.0},
    #{card: "c4", merchant: "m4", amount: 300.0},
    #{card: (),   merchant: "m4", amount: 10.0},   // fehlende Karte: wird uebersprungen
];

let known_fraud = "c1";
let g = graph_from_records(trx, "card", "merchant", "amount");
print(`Graph: ${g}`);

let pr = g.pagerank();
let bc = g.betweenness();

for card in ["c1", "c2", "c3", "c4"] {
    let hops = g.shortest_path_length(card, known_fraud) ?? "kein Pfad";
    let ring = g.component_size(card);
    print(`${card}: Abstand zu ${known_fraud} = ${hops}, Komponente = ${ring}, PageRank = ${pr[card]}, Betweenness = ${bc[card]}`);
}

let near = g.neighborhood(known_fraud, 4).filter(|n| n.starts_with("c"));
print(`Karten innerhalb 4 Hops von ${known_fraud}: ${near}`);
near
