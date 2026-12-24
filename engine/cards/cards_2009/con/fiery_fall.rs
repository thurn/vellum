// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Fall {5}{R}
//! Instant
//!
//! Fiery Fall deals 5 damage to target creature.
//! Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread fae10a503dba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryFall
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::typecycling(
            mana("{1}{R}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
