// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoshi Island Plaza {3}{G}
//! Legendary Enchantment — Shrine
//!
//! When Kyoshi Island Plaza enters, search your library for up to X basic land cards, where X is
//! the number of Shrines you control. Put those cards onto the battlefield tapped, then shuffle.
//! Whenever another Shrine you control enters, search your library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SHRINE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Shrine),
    Filter::Whose(&Players::You),
]);
const SHRINES: Amount = Amount::Count(&permanents(SHRINE_YOU_CONTROL));
const ANOTHER_SHRINE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::Another(SHRINE_YOU_CONTROL));

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::KyoshiIslandPlaza
    .abilities(&[
        when_enters(&Effect::Search {
            player: you(),
            filter: BASIC_LAND,
            count: SHRINES,
            found: Found::OntoBattlefieldTapped,
        }),
        Ability::triggered(&ANOTHER_SHRINE_ENTERS).effect(&search(
            you(),
            BASIC_LAND,
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
