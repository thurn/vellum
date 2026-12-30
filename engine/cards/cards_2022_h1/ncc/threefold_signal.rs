// Generated from the card store by `just card header`: notes go below the end marker.
//! Threefold Signal {3}
//! Artifact
//!
//! When this artifact enters, scry 3.
//! Each spell you cast that's exactly three colors has replicate {3}. (When you cast it, copy it
//! for each time you paid its replicate cost. You may choose new targets for the copies. A copy of
//! a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreefoldSignal
    .abilities(&[
        when_enters(&scry(you(), 3)),
        Ability::rule_change(&RuleChange::spells_have_replicate_for(
            Filter::ColorCount(3),
            mana("{3}"),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIGNAL: &str = Card::ThreefoldSignal;
    const THREE: &str = Card::RhoxWarMonk;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a three-color creature replicated twice makes two tokens")
            .interaction(&[THREE])
            .hand(P0, &[THREE])
            .battlefield(
                P0,
                &[
                    SIGNAL,
                    Card::Forest,
                    Card::Plains,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(THREE),
                ME.chooses_number(2),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(THREE, 3),
                ME.tapped(Card::Mountain, 6),
            ]),
        Scenario::new("a two-color spell has no replicate")
            .interaction(&[Card::LightningHelix])
            .hand(P0, &[Card::LightningHelix])
            .battlefield(
                P0,
                &[
                    SIGNAL,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::LightningHelix),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.tapped(Card::Mountain, 1),
            ]),
    ];
}
