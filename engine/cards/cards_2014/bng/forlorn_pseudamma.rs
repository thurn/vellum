// Generated from the card store by `just card header`: notes go below the end marker.
//! Forlorn Pseudamma {3}{B}
//! Creature — Zombie, 2/1
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2
//! black Zombie enchantment creature token.
// End of the generated card header.
// Provisional (unread bac377a4316b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Forlorn Pseudamma
static ZOMBIE: CardDef = Token::ZombieTokenB22EnchantmentCreatureZombie.card();

pub static CARD: CardDef = Printed::ForlornPseudamma
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{B}")),
            if_then(if_you_do(), &create_tokens(you(), &ZOMBIE, 1)),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
