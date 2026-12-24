// Generated from the card store by `just card header`: notes go below the end marker.
//! Assemble the Legion {3}{R}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, put a muster counter on this enchantment. Then create a 1/1 red
//! and white Soldier creature token with haste for each muster counter on this enchantment.
// End of the generated card header.
// Provisional (unread fbe117992efe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Assemble the Legion
static SOLDIER: CardDef = Token::SoldierTokenWr.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::AssembleTheLegion
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Muster, 1),
            create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Counters(Objects::This, CounterKind::Muster),
                Arrival::NONE,
            ),
        ])),
    ])
    .card()
    .creating(&[&SOLDIER]);
