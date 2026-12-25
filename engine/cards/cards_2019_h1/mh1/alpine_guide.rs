// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Guide {2}{R}
//! Snow Creature — Human Scout, 3/3
//!
//! When this creature enters, you may search your library for a Mountain card, put that card onto
//! the battlefield tapped, then shuffle.
//! This creature attacks each combat if able.
//! When this creature leaves the battlefield, sacrifice a Mountain.
// End of the generated card header.
// Provisional (unread 260ea7d5d9db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineGuide
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Mountain),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice_chosen(
            you(),
            Filter::Subtype(Subtype::Mountain),
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
