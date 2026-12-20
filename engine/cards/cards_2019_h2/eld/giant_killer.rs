// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Killer {W}
//! Creature — Human Peasant, 1/2
//!
//! {1}{W}, {T}: Tap target creature.
//!
//! Chop Down {2}{W}
//! Instant — Adventure
//!
//! Destroy target creature with power 4 or greater. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Phase draft f90f774dfde3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GiantKiller,
    PrintedShape::GiantKiller,
    &[
        Printed::GiantKiller.abilities(&[Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::TAP],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))]),
        Printed::ChopDown.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ))
            .effect(&destroy(target()))]),
    ],
);
