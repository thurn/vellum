// Generated from the card store by `just card header`: notes go below the end marker.
//! Exquisite Huntmaster {3}{B}
//! Creature — Elf Warrior, 4/2
//!
//! When this creature dies, create a 1/1 green Elf Warrior creature token.
//! Encore {4}{B} ({4}{B}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 51e7afa2589f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Exquisite Huntmaster
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ExquisiteHuntmaster
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::encore(
            mana("{4}{B}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
