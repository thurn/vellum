// Generated from the card store by `just card header`: notes go below the end marker.
//! Rictus Robber {3}{B}
//! Creature — Zombie Rogue, 4/3
//!
//! When this creature enters, if a creature died this turn, create a 2/2 blue and black Zombie
//! Rogue creature token.
//! Plot {2}{B} (You may pay {2}{B} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft 7efbdccfb02b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rictus Robber
static ZOMBIE_ROGUE: CardDef = Token::ZombieRogueToken.card();

pub static CARD: CardDef = Printed::RictusRobber
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &ZOMBIE_ROGUE, 1)),
        Ability::plot(mana("{2}{B}")),
    ])
    .card()
    .creating(&[&ZOMBIE_ROGUE]);
