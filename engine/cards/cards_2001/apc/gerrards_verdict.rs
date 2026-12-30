// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard's Verdict {W}{B}
//! Sorcery
//!
//! Target player discards two cards. You gain 3 life for each land card discarded this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TARGET: Players = target_player();
const DISCARDED_LANDS: Amount = Amount::Count(&Objects::Matching(
    &Objects::DiscardedBy(&TARGET),
    Filter::Types(Types::LAND),
));

pub static CARD: CardDef = Printed::GerrardsVerdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            Effect::GainLife {
                player: you(),
                amount: Amount::Times(3, &DISCARDED_LANDS),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VERDICT: &str = Card::GerrardsVerdict;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each land card discarded is worth 3 life")
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .hand(P0, &[VERDICT])
            .hand(P1, &[ISLAND, FOREST])
            .actions(&[
                ME.casts(VERDICT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(ISLAND),
                THEM.has(Zone::Graveyard, ISLAND, 1),
                THEM.has(Zone::Graveyard, FOREST, 1),
                ME.life(26),
            ]),
        Scenario::new("A hand of one land card gains 3 life")
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .hand(P0, &[VERDICT])
            .hand(P1, &[ISLAND])
            .actions(&[
                ME.casts(VERDICT),
                ME.targets_player(THEM),
                Resolve,
                ME.life(23),
            ]),
        Scenario::new("Nonland cards discarded gain no life")
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .hand(P0, &[VERDICT])
            .hand(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.casts(VERDICT),
                ME.targets_player(THEM),
                Resolve,
                ME.life(20),
            ]),
        // Rest in Peace exiles what would go to the graveyard. The cards were still discarded.
        Scenario::new("A land card exiled instead of going to the graveyard still counts")
            .interaction(&[Card::RestInPeace])
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .battlefield(P1, &[Card::RestInPeace])
            .hand(P0, &[VERDICT])
            .hand(P1, &[ISLAND, FOREST])
            .actions(&[
                ME.casts(VERDICT),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(ISLAND),
                THEM.has(Zone::Exile, ISLAND, 1),
                THEM.has(Zone::Exile, FOREST, 1),
                ME.life(26),
            ]),
    ];
}
