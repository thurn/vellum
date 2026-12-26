// Generated from the card store by `just card header`: notes go below the end marker.
//! Inscription of Ruin {2}{B}
//! Sorcery
//!
//! Kicker {2}{B}{B}
//! Choose one. If this spell was kicked, choose any number instead.
//! • Target opponent discards two cards.
//! • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
//! • Destroy target creature with mana value 3 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InscriptionOfRuin
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::modal(&Modal::any_if_kicked(&[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                mana_value_at_most(3),
            ]))],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::InscriptionOfRuin;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, &[Card::Swamp; 7])
        .hand(P1, &[Card::Forest; 3])
        .battlefield(P1, &[BEARS]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("kicked, two modes and none with no legal target")
            .actions(&[
                KICKED,
                // No creature card is in the graveyard, so its mode is not offered.
                ME.deciding(DecisionKind::Mode, 3),
                mode(2),
                mode(0),
                Resolve,
                THEM.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        BASE.titled("kicked, all three modes")
            .graveyard(P0, &[GIANT, Card::SavannahLions])
            .actions(&[
                KICKED,
                mode(0),
                mode(1),
                mode(2),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.controls(Card::SavannahLions, 1),
                ME.has(Zone::Graveyard, GIANT, 1),
            ]),
    ];
}
