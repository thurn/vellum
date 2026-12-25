// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Eärendil {3}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Scry 2, then draw two cards.
//! II — Create a Treasure token and a 2/2 blue Bird creature token with flying.
//! III — Put a flying counter on each creature you control without flying.
// End of the generated card header.
// Provisional (unread 58ce46b32914, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Song of Eärendil
use crate::tokens::TREASURE;
static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SongOfEarendil
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[scry(you(), 2), draw(you(), 2)])),
        Ability::chapter(2).effect(&sequence(&[
            create_tokens(you(), &TREASURE, 1),
            create_tokens(you(), &BIRD, 1),
        ])),
        Ability::chapter(3).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            CounterKind::Flying,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE, &BIRD]);
