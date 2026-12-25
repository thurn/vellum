// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Spike {1}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 colorless Thopter artifact creature token with flying,
//! then attach this Equipment to it.
//! Equipped creature gets +1/+0.
//! Equip {2}
// End of the generated card header.
// Provisional (unread e8d335214893, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Barbed Spike
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BarbedSpike
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &THOPTER, 1),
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
    .creating(&[&THOPTER]);
