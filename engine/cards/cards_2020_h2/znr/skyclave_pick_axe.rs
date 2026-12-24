// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Pick-Axe {G}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn.
//! Equip {2}{G} ({2}{G}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 1adc5e65426e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SkyclavePickAxe
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{2}{G}")),
    ])
    .card();
