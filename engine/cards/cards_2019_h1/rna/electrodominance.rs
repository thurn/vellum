// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrodominance {X}{R}{R}
//! Instant
//!
//! Electrodominance deals X damage to any target. You may cast a spell with mana value X or less
//! from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Electrodominance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            may_cast_below(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE,
                Amount::Plus(1, &Amount::X),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOMINANCE: &str = Card::Electrodominance;
    const GIANT: &str = Card::BonecrusherGiant;

    const CAST: Scenario = Scenario::setup()
        .interaction(&[GIANT])
        .hand(P0, &[DOMINANCE, GIANT])
        .battlefield(P0, &[Card::Mountain; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("Electrodominance with X 2 casts Stomp, not Bonecrusher Giant")
            .actions(&[
                ME.casts(DOMINANCE),
                ME.x(2),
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
                THEM.life(16),
                ME.has(Zone::Exile, GIANT, 1),
            ]),
        CAST.titled("Electrodominance with X 1 cannot cast either face")
            .actions(&[
                ME.casts(DOMINANCE),
                ME.x(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.has(Zone::Hand, GIANT, 1),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
    ];
}
