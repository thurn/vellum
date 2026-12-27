// Generated from the card store by `just card header`: notes go below the end marker.
//! Banishing Stroke {5}{W}
//! Instant
//!
//! Put target artifact, creature, or enchantment on the bottom of its owner's library.
//! Miracle {W} (You may cast this card for its miracle cost when you draw it if it's the first card
//! you drew this turn.)
// End of the generated card header.
// Provisional (unread 16637065149f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanishingStroke
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Miracle(mana("{W}"))])
    .card();
