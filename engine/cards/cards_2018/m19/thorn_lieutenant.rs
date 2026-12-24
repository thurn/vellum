// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn Lieutenant {1}{G}
//! Creature — Elf Warrior, 2/3
//!
//! Whenever this creature becomes the target of a spell or ability an opponent controls, create a
//! 1/1 green Elf Warrior creature token.
//! {5}{G}: This creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread c953a27a1599, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thorn Lieutenant
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ThornLieutenant
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
