// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Shortsword {3}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 2/2 red Dwarf creature token, then attach this Equipment to
//! it.
//! Equipped creature gets +1/+2.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 1a61f820aac7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dwarven Shortsword
static DWARF: CardDef = Token::DwarfToken.card();

pub static CARD: CardDef = Printed::DwarvenShortsword
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &DWARF, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&DWARF]);
