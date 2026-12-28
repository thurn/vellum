// Generated from the card store by `just card header`: notes go below the end marker.
//! Adarkar Valkyrie {4}{W}{W}
//! Snow Creature — Angel, 4/5
//!
//! Flying, vigilance
//! {T}: When target creature other than this creature dies this turn, return that card to the
//! battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdarkarValkyrie
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature().other())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&put_onto_battlefield(
            &onto_battlefield_under(that_card(), Players::You),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::AdarkarValkyrie;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("an opponent's creature dies this turn and returns under your control")
        .interaction(&[Card::Murder])
        .battlefield(P0, &[SELF, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::Murder])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(SELF, 0),
            Resolve,
            ME.casts(Card::Murder),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ])];
}
