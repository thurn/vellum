// Generated from the card store by `just card header`: notes go below the end marker.
//! Nath of the Gilt-Leaf {3}{B}{G}
//! Legendary Creature — Elf Warrior, 4/4
//!
//! At the beginning of your upkeep, you may have target opponent discard a card at random.
//! Whenever an opponent discards a card, you may create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Provisional (unread 0edde62f8e70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nath of the Gilt-Leaf
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::NathOfTheGiltLeaf
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&may(
                you(),
                &discard_at_random(target_player(), Amount::Fixed(1)),
            )),
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&may(you(), &create_tokens(you(), &ELF_WARRIOR, 1))),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
