// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Exorcist {3}{W}{W}
//! Creature — Human Cleric, 3/4
//!
//! {T}: Exile target creature card from a graveyard. That card deals damage equal to its power to
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessExorcist
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
        .effect(&sequence(&[
            exile(target()),
            damage_from(
                those(),
                &Recipients::Permanents(this()),
                Amount::Power(those()),
            ),
        ]))])
    .card();
