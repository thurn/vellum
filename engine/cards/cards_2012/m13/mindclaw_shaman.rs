// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindclaw Shaman {4}{R}
//! Creature — Lizard Shaman, 2/2
//!
//! When this creature enters, target opponent reveals their hand. You may cast an instant or
//! sorcery spell from among those cards without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindclawShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                &const { CastTerms::FREE.spells(const { &instant_or_sorcery() }) },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAMAN: &str = Card::MindclawShaman;
    const GIANT: &str = Card::BonecrusherGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Stomp is an instant although the card that has it is a creature card.
        Scenario::new("Mindclaw Shaman casts Stomp from the opponent's hand")
            .hand(P0, &[SHAMAN])
            .hand(P1, &[GIANT])
            .battlefield(P0, &[Card::Mountain; 5])
            .actions(&[
                ME.casts(SHAMAN),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.answers(
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: GIANT,
                        face: FaceIx::BACK,
                        costs: Castings::NONE,
                    },
                ),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Exile, GIANT, 1),
            ]),
    ];
}
