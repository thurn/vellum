// Generated from the card store by `just card header`: notes go below the end marker.
//! Draugr's Helm {1}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {2}{B}. If you do, create a 2/2 black Zombie Berserker
//! creature token, then attach this Equipment to it.
//! Equipped creature gets +2/+2 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Equip {4}
// End of the generated card header.
// Provisional (unread 23e44f07c95b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Draugr's Helm
static ZOMBIE_BERSERKER: CardDef = Token::ZombieBerserkerToken.card();

pub static CARD: CardDef = Printed::DraugrsHelm
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}{B}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &ZOMBIE_BERSERKER, 1),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_BERSERKER]);
