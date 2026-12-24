// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil Tracer {1}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (unread b94fc381bac4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SigilTracer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )],
    ))
    .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
    .effect(&copy_spell(target()))])
    .card();
