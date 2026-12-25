// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Blade {1}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 white Soldier creature token, then attach this
//! Equipment to it.
//! Equipped creature gets +1/+1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread c9fb69835c43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ancestral Blade
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::AncestralBlade
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &SOLDIER, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&SOLDIER]);
