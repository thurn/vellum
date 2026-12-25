// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Angel Armor {3}{W}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 white Soldier creature token, then attach this
//! Equipment to it.
//! Equipped creature gets +3/+3 and has flying and vigilance.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 61cb0c9459fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Midnight Angel Armor
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::MidnightAngelArmor
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &SOLDIER, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&SOLDIER]);
