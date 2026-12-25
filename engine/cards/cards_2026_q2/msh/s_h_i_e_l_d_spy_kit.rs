// Generated from the card store by `just card header`: notes go below the end marker.
//! S.H.I.E.L.D. Spy Kit {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks alone, untap it and scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 5d0c551014ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SHIELDSpyKit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const { Trigger::attacks_alone(vellum_card::Subject::AttachedTo, Players::You) },
        )
        .effect(&sequence(&[Effect::Untap(that_card()), scry(you(), 1)])),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
