// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Aethermage {1}{U}
//! Creature — Vedalken Wizard, 1/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, return target Sliver to its owner's hand.
//! Wizardcycling {3} ({3}, Discard this card: Search your library for a Wizard card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenAethermage
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Sliver),
            ))
            .effect(&return_to_hand(target())),
        Ability::typecycling(
            mana("{3}"),
            &typecycling_search(Filter::Subtype(Subtype::Wizard)),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
