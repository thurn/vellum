// Generated from the card store by `just card header`: notes go below the end marker.
//! The First Iroan Games {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Create a 1/1 white Human Soldier creature token.
//! II — Put three +1/+1 counters on target creature you control.
//! III — If you control a creature with power 4 or greater, draw two cards.
//! IV — Create a Gold token. (It's an artifact with "Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (unread 0bd16f9751eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The First Iroan Games
use crate::tokens::GOLD;
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::TheFirstIroanGames
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
        Ability::chapter(3).effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 2),
        )),
        Ability::chapter(4).effect(&create_tokens(you(), &GOLD, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER, &GOLD]);
