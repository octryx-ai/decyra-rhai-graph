// Example: card-merchant network built from transactions, general graph metrics.
// The assessment (what counts as "suspicious") is business logic and deliberately lives in the script.

let trx = [
    #{card: "c1", merchant: "m1", amount: 120.0},
    #{card: "c2", merchant: "m1", amount: 80.0},
    #{card: "c2", merchant: "m2", amount: 40.0},
    #{card: "c3", merchant: "m2", amount: 55.0},
    #{card: "c3", merchant: "m3", amount: 15.0},
    #{card: "c4", merchant: "m4", amount: 300.0},
    #{card: (),   merchant: "m4", amount: 10.0},   // missing card: skipped
];

let known_fraud = "c1";
let g = graph_from_records(trx, "card", "merchant", "amount");
print(`Graph: ${g}`);

let pr = g.pagerank();
let bc = g.betweenness();

for card in ["c1", "c2", "c3", "c4"] {
    let hops = g.shortest_path_length(card, known_fraud) ?? "no path";
    let ring = g.component_size(card);
    print(`${card}: distance to ${known_fraud} = ${hops}, component = ${ring}, PageRank = ${pr[card]}, Betweenness = ${bc[card]}`);
}

let near = g.neighborhood(known_fraud, 4).filter(|n| n.starts_with("c"));
print(`Cards within 4 hops of ${known_fraud}: ${near}`);
near
