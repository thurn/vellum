// Generated from the card store by `just card header`: notes go below the end marker.
//! Dodecapod {4}
//! Artifact Creature — Golem, 3/3
//!
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield with two +1/+1 counters on it instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dodecapod
    .abilities(&[
        Ability::replacing(&Replacement::discarded_onto_battlefield_with(
            CounterKind::PlusOne,
            2,
        ))
        .in_hand(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DODECAPOD: &str = Card::Dodecapod;
    const MIND_ROT: &str = Card::MindRot;

    /// `P1`'s main phase, with Mind Rot to cast at the Dodecapod in `P0`'s hand.
    const fn mind_rot(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[MIND_ROT])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[DODECAPOD])
            .hand(P1, &[MIND_ROT])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
    }

    pub const SCENARIOS: &[Scenario] = &[
        mind_rot("an opponent's discard spell puts it onto the battlefield with two counters")
            .actions(&[
                THEM.casts(MIND_ROT),
                THEM.targets_player(ME),
                Resolve,
                ME.counters(DODECAPOD, CounterKind::PlusOne, 2),
                ME.pt(DODECAPOD, 5, 5),
                ME.has(Zone::Graveyard, DODECAPOD, 0),
            ]),
        mind_rot("one chosen from several cards for an opponent's discard spell still enters")
            .hand(P0, &[DODECAPOD, Prop::Vanilla, Prop::Flier])
            .actions(&[
                THEM.casts(MIND_ROT),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(DODECAPOD),
                ME.picks(Prop::Vanilla),
                ME.pt(DODECAPOD, 5, 5),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Flier, 1),
            ]),
        mind_rot("Hardened Scales adds to the counters it enters with")
            .interaction(&[MIND_ROT, Card::HardenedScales])
            .battlefield(P0, &[Card::HardenedScales])
            .actions(&[
                THEM.casts(MIND_ROT),
                THEM.targets_player(ME),
                Resolve,
                ME.counters(DODECAPOD, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("of three players, only the one who discards it gets it")
            .seats(3)
            .interaction(&[MIND_ROT])
            .at(3, P2, TurnStep::PrecombatMain)
            .hand(P1, &[DODECAPOD, DODECAPOD])
            .hand(P2, &[MIND_ROT])
            .battlefield(P2, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                Player(P2).casts(MIND_ROT),
                Player(P2).targets_player(THEM),
                Resolve,
                THEM.controls(DODECAPOD, 2),
                THEM.pt(DODECAPOD, 5, 5),
                ME.controls(DODECAPOD, 0),
                Player(P2).controls(DODECAPOD, 0),
            ]),
        Scenario::new("its owner's own discard spell puts it into the graveyard")
            .interaction(&[MIND_ROT])
            .hand(P0, &[DODECAPOD, MIND_ROT])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(MIND_ROT),
                ME.targets_player(ME),
                Resolve,
                ME.controls(DODECAPOD, 0),
                ME.has(Zone::Graveyard, DODECAPOD, 1),
            ]),
    ];
}
