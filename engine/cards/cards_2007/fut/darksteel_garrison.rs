// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Garrison {2}
//! Artifact — Fortification
//!
//! Fortified land has indestructible.
//! Whenever fortified land becomes tapped, target creature gets +1/+1 until end of turn.
//! Fortify {3} ({3}: Attach to target land you control. Fortify only as a sorcery. This card enters
//! unattached and stays on the battlefield if the land leaves.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelGarrison
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::fortify(mana("{3}")),
    ])
    .card();
