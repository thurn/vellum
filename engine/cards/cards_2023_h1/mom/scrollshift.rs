// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrollshift {2}{W}
//! Instant
//!
//! Exile up to one target artifact, creature, or enchantment you control, then return it to the
//! battlefield under its owner's control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 867f08c9e880, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scrollshift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            draw(you(), 1),
        ]))])
    .card();
