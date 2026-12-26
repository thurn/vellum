// Generated from the card store by `just card header`: notes go below the end marker.
//! Medomai's Prophecy {1}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Scry 2.
//! II — Choose a card name.
//! III — When you cast a spell with the chosen name for the first time this turn, draw two cards.
//! IV — Look at the top card of each player's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardName);

pub static CARD: CardDef = Printed::MedomaisProphecy
    .abilities(&[
        Ability::chapter(1).effect(&scry(you(), 2)),
        Ability::chapter(2).effect(&choose_value(you(), ChosenKind::CardName)),
        // Once a spell with the name has been cast this turn, no later one is the first.
        Ability::chapter(3).effect(&if_then(
            Condition::Not(&Condition::CastSpellThisTurn(Players::You, &CHOSEN)),
            &delay(4),
        )),
        Ability::chapter(4).effect(&look_at(you(), top_of_library(&Players::EachPlayer, 1))),
        Ability::triggered(&Trigger::casts(Players::You, CHOSEN).next()).effect(&draw(you(), 2)),
    ])
    .card();
