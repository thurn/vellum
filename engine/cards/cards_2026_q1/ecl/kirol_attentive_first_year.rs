// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirol, Attentive First-Year {1}{R/W}{R/W}
//! Legendary Creature — Vampire Cleric, 3/3
//!
//! Tap two untapped creatures you control: Copy target triggered ability you control. You may
//! choose new targets for the copy. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 460098671c5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KirolAttentiveFirstYear
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .once_each_turn()
    .target(&TargetSpec::one(
        TargetKind::TriggeredAbility,
        Filter::Whose(&Players::You),
    ))
    .effect(&copy_spell(target()))])
    .card();
