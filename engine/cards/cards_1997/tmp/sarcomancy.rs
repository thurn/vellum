// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarcomancy {B}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 black Zombie creature token.
//! At the beginning of your upkeep, if there are no Zombies on the battlefield, this enchantment
//! deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 503a7f0d541f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sarcomancy
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::Sarcomancy
    .abilities(&[
        when_enters(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
