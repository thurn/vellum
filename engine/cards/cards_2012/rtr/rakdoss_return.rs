// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos's Return {X}{B}{R}
//! Sorcery
//!
//! Rakdos's Return deals X damage to target opponent or planeswalker. That player or that
//! planeswalker's controller discards X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RakdossReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            Effect::Discard {
                player: Players::TargetOrController(SpecIx::new(0)),
                count: Amount::X,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rakdos's Return at a planeswalker makes its controller discard")
                .interaction(&[Card::JaceBeleren])
                .battlefield(
                    P0,
                    &[Card::Swamp, Card::Mountain, Card::Mountain, Card::Mountain],
                )
                .battlefield(P1, &[Card::JaceBeleren])
                .hand(P0, &[Card::RakdossReturn])
                .hand(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::RakdossReturn),
                    ME.x(2),
                    ME.targets(Card::JaceBeleren),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::Island, 2),
                    THEM.life(20),
                ]),
        ];
}
