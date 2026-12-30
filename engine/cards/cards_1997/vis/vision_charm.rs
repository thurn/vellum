// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision Charm {U}
//! Instant
//!
//! Choose one —
//! • Target player mills four cards.
//! • Choose a land type and a basic land type. Each land of the first chosen type becomes the
//! second chosen type until end of turn.
//! • Target artifact phases out. (While it's phased out, it's treated as though it doesn't exist.
//! It phases in before its controller untaps during their next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&mill(target_player(), 4), &[TargetSpec::player()]),
        Mode::new(
            &sequence(&[
                choose_value(you(), ChosenKind::LandType),
                choose_value(you(), ChosenKind::BasicLandType),
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Chosen(ChosenKind::LandType),
                    ])),
                    &[Modification::Chosen {
                        kind: ChosenKind::BasicLandType,
                        set: true,
                    }],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
        Mode::new(
            &phase_out(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARM: &str = Card::VisionCharm;
    const TROPICAL: &str = Card::TropicalIsland;

    pub const SCENARIOS: &[Scenario] = &[
        // A land with the first type and another loses both. A land of another type stays as it is.
        Scenario::new("Vision Charm turns every Island into a Swamp until end of turn")
            .interaction(&[TROPICAL])
            .hand(P0, &[CHARM])
            .battlefield(P0, &[Card::Island, Card::Plains])
            .library(P0, &[Card::Island; 2])
            .battlefield(P1, &[TROPICAL])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.chooses_named("Island"),
                ME.chooses_named("Swamp"),
                advance_to(1, TurnStep::End),
                ME.has_subtype(Card::Island, Subtype::Swamp, true),
                ME.has_subtype(Card::Island, Subtype::Island, false),
                ME.has_subtype(Card::Plains, Subtype::Plains, true),
                ME.has_subtype(Card::Plains, Subtype::Swamp, false),
                THEM.has_subtype(TROPICAL, Subtype::Swamp, true),
                THEM.has_subtype(TROPICAL, Subtype::Island, false),
                THEM.has_subtype(TROPICAL, Subtype::Forest, false),
                advance_to(2, TurnStep::Upkeep),
                ME.has_subtype(Card::Island, Subtype::Island, true),
                THEM.has_subtype(TROPICAL, Subtype::Forest, true),
            ]),
        // The first type may be nonbasic, where the second may not.
        Scenario::new("Vision Charm makes a Desert a Plains")
            .interaction(&[Card::Desert])
            .hand(P0, &[CHARM])
            .battlefield(P0, &[Card::Island])
            .battlefield(P1, &[Card::Desert])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.chooses_named("Desert"),
                ME.chooses_named("Plains"),
                advance_to(1, TurnStep::End),
                THEM.has_subtype(Card::Desert, Subtype::Plains, true),
                THEM.has_subtype(Card::Desert, Subtype::Desert, false),
                THEM.has_subtype(Card::Desert, Subtype::Desert, false),
                ME.has_subtype(Card::Island, Subtype::Island, true),
            ]),
    ];
}
