// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis Sculptor {3}{U}
//! Creature — Bird Wizard, 2/3
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! At the beginning of your upkeep, you may exile two cards from your graveyard. If you do, put a
//! +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisSculptor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::MayPay {
                player: you(),
                cost: Cost::part(&CostPart::exile(2, Zone::Graveyard, Filter::Any)),
            },
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .card();
