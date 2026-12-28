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
