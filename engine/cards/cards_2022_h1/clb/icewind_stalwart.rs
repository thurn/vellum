// Generated from the card store by `just card header`: notes go below the end marker.
//! Icewind Stalwart {3}{W}
//! Creature — Tiefling Warrior, 3/3
//!
//! Protection Fighting Style — When this creature enters, exile up to one target non-Warrior
//! creature you control, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 98ebd6d13f54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcewindStalwart
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Warrior)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(0, "Protection Fighting Style")])
    .card();
