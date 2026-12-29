// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodcaller Scourge {5}{G}{G}
//! Creature — Dragon, 5/7
//!
//! Flying
//! Whenever one or more Dragons you control deal combat damage to a player, you may put a permanent
//! card with mana value less than or equal to that damage from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_DRAGONS: Filter = Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()]);

const PERMANENT_WITH_MV_AT_MOST_DAMAGE: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Carried),
    ),
]);

pub static CARD: CardDef = Printed::BroodcallerScourge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        YOUR_DRAGONS,
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &Players::You, PERMANENT_WITH_MV_AT_MOST_DAMAGE),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters_if: None,
            counters: &[],
            changed: &[],
        }),
    ]))])
    .card();
