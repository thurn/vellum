// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Bow {G}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {2}. If you do, create a 1/1 green Elf Warrior creature
//! token, then attach this Equipment to it.
//! Equipped creature gets +1/+2 and has reach.
//! Equip {3}
// End of the generated card header.
// Provisional (unread a09abd8cbbfa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elven Bow
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ElvenBow
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &ELF_WARRIOR, 1),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&ELF_WARRIOR]);
