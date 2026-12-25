// Generated from the card store by `just card header`: notes go below the end marker.
//! Headsplitter {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 black Assassin creature token with menace, then attach
//! this Equipment to it.
//! Equipped creature gets +1/+0.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread cbb44e8c323c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Headsplitter
static ASSASSIN: CardDef = Token::AssassinToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::Headsplitter
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ASSASSIN, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ASSASSIN]);
