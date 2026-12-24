// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashin Sunshield {3}{W}
//! Creature — Human Warrior, 3/4
//!
//! When this creature enters, exile up to two target cards from a single graveyard.
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArashinSunshield
    .abilities(&[
        when_enters(&exile(target()))
            .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner()),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
