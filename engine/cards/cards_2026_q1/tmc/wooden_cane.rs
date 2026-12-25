// Generated from the card store by `just card header`: notes go below the end marker.
//! Wooden Cane {3}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 2/2 red Mutant creature token, then attach this Equipment
//! to it.
//! Equipped creature gets +2/+1.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 021f548e9153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wooden Cane
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::WoodenCane
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &MUTANT, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&MUTANT]);
