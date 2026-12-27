// Generated from the card store by `just card header`: notes go below the end marker.
//! Faceless Devourer {2}{B}
//! Creature — Nightmare Horror, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! When this creature enters, exile another target creature with shadow.
//! When this creature leaves the battlefield, return the exiled card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FacelessDevourer
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::SHADOW),
                    ]),
                )
                .other(),
            )
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
