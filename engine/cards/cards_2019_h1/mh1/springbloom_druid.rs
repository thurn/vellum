// Generated from the card store by `just card header`: notes go below the end marker.
//! Springbloom Druid {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! When this creature enters, you may sacrifice a land. If you do, search your library for up to
//! two basic land cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread bfa7011dc263, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringbloomDruid
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
        ),
        if_then(
            Condition::Did,
            &Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::OntoBattlefieldTapped,
            },
        ),
    ]))])
    .card();
