// Generated from the card store by `just card header`: notes go below the end marker.
//! Valkyrie's Sword {1}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {4}{W}. If you do, create a 4/4 white Angel Warrior
//! creature token with flying and vigilance, then attach this Equipment to it.
//! Equipped creature gets +2/+1.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 0f2c11728b1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Valkyrie's Sword
static ANGEL_WARRIOR: CardDef = Token::AngelWarriorToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::ValkyriesSword
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{4}{W}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &ANGEL_WARRIOR, 1),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&ANGEL_WARRIOR]);
