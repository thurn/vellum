// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Honored Dead {B}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target nonland permanent.
//! II — Mill three cards.
//! III — You may discard a card. When you do, return target creature or land card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenTheHonoredDead
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(nonland()))
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&mill(you(), 3)),
        Ability::chapter(3).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            reflexive(Condition::Did, 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[creature(), land()]),
                yours(),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
