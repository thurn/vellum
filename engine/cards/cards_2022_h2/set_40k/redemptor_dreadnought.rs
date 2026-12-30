// Generated from the card store by `just card header`: notes go below the end marker.
//! Redemptor Dreadnought {5}
//! Artifact Creature — Astartes Dreadnought, 4/4
//!
//! Fallen Warrior — As an additional cost to cast this spell, you may exile a creature card from
//! your graveyard.
//! Trample
//! Plasma Incinerator — Whenever this creature attacks, if a card is exiled with it, it gets +X/+X
//! until end of turn, where X is the power of the exiled card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CARD_IS_EXILED: Condition = exists(&exiled_with_this());

static ITS_POWER: Amount = Amount::Power(exiled_with_this());

pub static CARD: CardDef = Printed::RedemptorDreadnought
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(1, Zone::Graveyard, creature())],
    }])
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(&ITS_POWER, &ITS_POWER)],
        Duration::EndOfTurn,
    ))
    .only_if(&A_CARD_IS_EXILED)])
    .flavor_words(&[
        FlavorWord::of_cost(0, "Fallen Warrior"),
        FlavorWord::new(0, "Plasma Incinerator"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DREADNOUGHT: &str = Card::RedemptorDreadnought;
    /// A 3/3.
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Redemptor Dreadnought grows by the power of the card exiled to cast it")
            .interaction(&[GIANT])
            .battlefield(P0, &[Card::Mountain; 5])
            .graveyard(P0, &[GIANT])
            .hand(P0, &[DREADNOUGHT])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: DREADNOUGHT,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.has(Zone::Exile, GIANT, 1),
                Resolve,
                ME.pt(DREADNOUGHT, 4, 4),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DREADNOUGHT),
                Resolve,
                ME.pt(DREADNOUGHT, 7, 7),
            ]),
        Scenario::new("Redemptor Dreadnought cast without exiling a card does not grow")
            .interaction(&[GIANT])
            .battlefield(P0, &[Card::Mountain; 5])
            .graveyard(P0, &[GIANT])
            .hand(P0, &[DREADNOUGHT])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(DREADNOUGHT),
                ME.has(Zone::Graveyard, GIANT, 1),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DREADNOUGHT),
                stack(0),
                ME.pt(DREADNOUGHT, 4, 4),
            ]),
    ];
}
