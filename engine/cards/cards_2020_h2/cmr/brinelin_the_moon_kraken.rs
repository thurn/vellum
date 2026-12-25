// Generated from the card store by `just card header`: notes go below the end marker.
//! Brinelin, the Moon Kraken {6}{U}{U}
//! Legendary Creature — Kraken, 6/8
//!
//! When Brinelin enters and whenever you cast a spell with mana value 6 or greater, you may return
//! target nonland permanent to its owner's hand.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 23d7d52cec0c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = const { Trigger::casts(Players::You, mana_value_at_least(6)) };
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::BrinelinTheMoonKraken
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
