// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Hammer {2}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {2}. If you do, create a 2/1 red Dwarf Berserker
//! creature token, then attach this Equipment to it.
//! Equipped creature gets +3/+0 and has trample.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 48ac2004b8b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dwarven Hammer
static DWARF_BERSERKER: CardDef = Token::DwarfBerserkerToken.card();

pub static CARD: CardDef = Printed::DwarvenHammer
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &DWARF_BERSERKER, 1),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&DWARF_BERSERKER]);
