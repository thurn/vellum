// Generated from the card store by `just card header`: notes go below the end marker.
//! HYDRA Disintegrator {4}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 2/1 black Villain creature token with menace, then attach
//! this Equipment to it. (A creature with menace can't be blocked except by two or more creatures.)
//! Equipped creature gets +3/+3.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread bcb255000a06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: HYDRA Disintegrator
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::HydraDisintegrator
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &VILLAIN, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&VILLAIN]);
