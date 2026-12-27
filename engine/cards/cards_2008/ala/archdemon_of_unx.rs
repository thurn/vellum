// Generated from the card store by `just card header`: notes go below the end marker.
//! Archdemon of Unx {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice a non-Zombie creature, then create a 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Provisional (unread b0e5c56c7bbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Archdemon of Unx
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::ArchdemonOfUnx
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_chosen(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Zombie)),
                ]),
                1,
            ),
            create_tokens(you(), &ZOMBIE, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ZOMBIE]);
