// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathknell Berserker {1}{B}
//! Creature — Elf Berserker, 2/2
//!
//! When this creature dies, if its power was 3 or greater, create a 2/2 black Zombie Berserker
//! creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deathknell Berserker
static ZOMBIE_BERSERKER: CardDef = Token::ZombieBerserkerToken.card();

pub static CARD: CardDef = Printed::DeathknellBerserker
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Compare(
            Amount::Power(Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&create_tokens(you(), &ZOMBIE_BERSERKER, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_BERSERKER]);
