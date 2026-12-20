// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacynian Priest {1}{W}
//! Creature — Human Cleric, 1/2
//!
//! {1}, {T}: Tap target non-Human creature.
// End of the generated card header.
// Phase draft 593fb56415a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynianPriest
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                ]),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
