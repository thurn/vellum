// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Trailblazer {B}{B}{B}
//! Creature — Zombie Scout, 2/2
//!
//! Tap an untapped Zombie you control: Target land becomes a Swamp until end of turn.
//! Tap an untapped Zombie you control: Target creature gains swampwalk until end of turn. (It can't
//! be blocked as long as defending player controls a Swamp.)
// End of the generated card header.
// Provisional (unread 309779ec63e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ZombieTrailblazer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::SWAMPWALK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
