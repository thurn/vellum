// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama of the East Tree {4}{G}{G}
//! Legendary Creature — Spirit, 6/6
//!
//! Reach
//! Whenever another permanent you control enters, if it wasn't put onto the battlefield with this
//! ability, you may put a permanent card with equal or lesser mana value from your hand onto the
//! battlefield.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_YOUR_PERMANENT: Filter = Filter::All(&[Filter::Types(Types::PERMANENT), yours()]);

const PERMANENT_CARD_AT_MOST_MV: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]);

pub static CARD: CardDef = Printed::KodamaOfTheEastTree
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::Another(ANOTHER_YOUR_PERMANENT),
        ))
        .only_if(&Condition::Not(&Condition::EnteredWithThisAbility))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &Players::You, PERMANENT_CARD_AT_MOST_MV),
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
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
