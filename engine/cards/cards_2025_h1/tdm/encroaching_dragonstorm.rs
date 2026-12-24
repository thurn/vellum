// Generated from the card store by `just card header`: notes go below the end marker.
//! Encroaching Dragonstorm {3}{G}
//! Enchantment
//!
//! When this enchantment enters, search your library for up to two basic land cards, put them onto
//! the battlefield tapped, then shuffle.
//! When a Dragon you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::EncroachingDragonstorm
    .abilities(&[
        when_enters(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        }),
        Ability::triggered(&DRAGON_ENTERS).effect(&return_to_hand(this())),
    ])
    .card();
