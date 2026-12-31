// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Vapors {1}{U}
//! Sorcery
//!
//! Lands target player controls don't untap during their next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaVapors
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::LAND),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mana Vapors keeps the Mountain that cast Lightning Bolt tapped")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::Mountain])
                .hand(P0, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Island, Card::Island])
                .hand(P1, &[Card::ManaVapors])
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Card::ManaVapors),
                    THEM.targets_player(ME),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.tapped(Card::Mountain, 1),
                ]),
        ];
}
