// Generated from the card store by `just card header`: notes go below the end marker.
//! Zodiark, Umbral God {B}{B}{B}{B}{B}
//! Legendary Creature — God, 5/5
//!
//! Indestructible
//! When Zodiark enters, each player sacrifices half the non-God creatures they control of their
//! choice, rounded down.
//! Whenever a player sacrifices another creature, put a +1/+1 counter on Zodiark.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_GOD_CREATURE: Filter =
    Filter::All(&[Filter::Not(&Filter::Subtype(Subtype::God)), creature()]);

pub static CARD: CardDef = Printed::ZodiarkUmbralGod
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        when_enters(&sacrifice_half(
            Players::EachPlayer,
            NON_GOD_CREATURE,
            &Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                NON_GOD_CREATURE,
            )),
            false,
        )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachPlayer,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
