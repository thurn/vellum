// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Levitator {3}{U}
//! Creature — Merfolk Wizard, 2/3
//!
//! {T}: Target creature gains flying until end of turn.
//! Whenever you cast a blue spell, you may untap this creature.
// End of the generated card header.
// Phase draft 3d1be8d07143: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowLevitator
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
