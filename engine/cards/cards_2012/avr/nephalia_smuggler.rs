// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephalia Smuggler {U}
//! Creature — Human Rogue, 1/1
//!
//! {3}{U}, {T}: Exile another target creature you control, then return that card to the battlefield
//! under your control.
// End of the generated card header.
// Provisional (unread 43d8797d7e64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NephaliaSmuggler
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
