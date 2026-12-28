// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mountain-king's Return {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1
//! white Human Soldier creature token.)
//! II — Return target creature card with mana value 3 or less from your graveyard to the
//! battlefield.
//! III — Put a +1/+1 counter on up to one target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::TheMountainKingsReturn
    .abilities(&[
        Ability::chapter(1).effect(&recruit()),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::chapter(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
