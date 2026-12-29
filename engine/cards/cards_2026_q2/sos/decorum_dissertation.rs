// Generated from the card store by `just card header`: notes go below the end marker.
//! Decorum Dissertation {3}{B}{B}
//! Sorcery — Lesson
//!
//! Target player draws two cards and loses 2 life.
//! Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a
//! copy of it from exile without paying its mana cost at the beginning of each of your first main
//! phases.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecorumDissertation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 2),
                lose_life(target_player(), 2),
            ])),
        Ability::paradigm(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISSERTATION: &str = Card::DecorumDissertation;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Decorum Dissertation exiles itself, declines first main copy, then casts copy next turn",
    )
    .battlefield(P0, &[Card::Swamp; 5])
    .hand(P0, &[DISSERTATION])
    .library(P0, &[Card::Swamp; 8])
    .library(P1, &[Card::Island; 8])
    .actions(&[
        ME.casts(DISSERTATION),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
        ME.has(Zone::Exile, DISSERTATION, 1),
        ME.has(Zone::Graveyard, DISSERTATION, 0),
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        THEM.life(18),
        advance_to(5, TurnStep::PrecombatMain),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, DISSERTATION),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(16),
        ME.has(Zone::Exile, DISSERTATION, 1),
    ])];
}
