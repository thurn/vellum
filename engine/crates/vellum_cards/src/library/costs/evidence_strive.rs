//! Strive's increase for each target beyond the first (see CR 601.2f), and collecting
//! evidence as an effect resolves (see CR 701.59a).

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CONSIGN: &str = names::CONSIGN_TO_DUST;
const COLLECTOR: &str = names::SAMPLE_COLLECTOR;
const SIGNET: &str = names::ARCANE_SIGNET;
const VAULT: &str = names::MEMORIAL_VAULT;
const DJINN: &str = names::MAHAMOTI_DJINN;

/// Consign to Dust's two targets cost its {2}{G} and one strive increase of {2}{G}: six of the
/// seven Forests tap, and both artifacts are destroyed.
pub const STRIVE: &[Scenario] = &[
    Scenario::new("Consign to Dust with two targets costs {4}{G}{G}")
        .interaction(&[SIGNET, VAULT])
        .hand(P0, &[CONSIGN])
        .battlefield(P0, &[names::FOREST; 7])
        .battlefield(P1, &[SIGNET, VAULT])
        .actions(&[
            ME.casts(CONSIGN),
            ME.target_count(2),
            // The Vault, the one artifact left, is the second target without a question.
            ME.targets(SIGNET),
            ME.tapped(names::FOREST, 6),
            Resolve,
            THEM.controls(SIGNET, 0),
            THEM.controls(VAULT, 0),
        ]),
    // In response, the opponent sacrifices the Signet to the Vault's ability. With one of its
    // two targets gone, Consign to Dust still resolves and destroys the other (see CR 608.2b).
    Scenario::new("Consign to Dust destroys the target still legal when the other is gone")
        .interaction(&[SIGNET, VAULT])
        .hand(P0, &[CONSIGN])
        .battlefield(P0, &[names::FOREST; 7])
        .battlefield(P1, &[SIGNET, VAULT])
        .actions(&[
            ME.casts(CONSIGN),
            ME.target_count(2),
            ME.targets(SIGNET),
            ME.tapped(names::FOREST, 6),
            THEM.activates(VAULT, 0),
            Resolve,
            // The Vault's ability and then Consign to Dust resolve.
            THEM.has(Zone::Graveyard, SIGNET, 1),
            THEM.controls(VAULT, 0),
            THEM.has(Zone::Graveyard, VAULT, 1),
        ]),
];

/// Sample Collector attacks, and its controller collects evidence 3 by exiling a card of mana
/// value 6 from their graveyard. When they do, it gets a +1/+1 counter, the only creature they
/// control.
pub const EVIDENCE: &[Scenario] =
    &[
        Scenario::new("Sample Collector collects evidence 3 when it attacks")
            .interaction(&[DJINN])
            .battlefield(P0, &[COLLECTOR])
            .graveyard(P0, &[DJINN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                ME.picks_up_to(DJINN),
                ME.has(Zone::Exile, DJINN, 1),
                ME.counters(COLLECTOR, CounterKind::PlusOne, 1),
                ME.pt(COLLECTOR, 3, 4),
            ]),
    ];
