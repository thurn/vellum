// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Ranks of the Dead {2}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, create X 2/2 black Zombie creature tokens, where X is half the
//! number of Zombies you control, rounded down.
// End of the generated card header.
// Provisional (unread 7f908447635f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Endless Ranks of the Dead
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::EndlessRanksOfTheDead
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &ZOMBIE,
                Amount::Half {
                    of: &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                    round_up: false,
                },
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&ZOMBIE]);
