// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulfire Eruption {6}{R}{R}{R}
//! Sorcery
//!
//! Choose any number of target creatures, planeswalkers, and/or players. For each of them, exile
//! the top card of your library, then Soulfire Eruption deals damage equal to that card's mana
//! value to that permanent or player. You may play the exiled cards until the end of your next
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulfireEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[
            for_each_target(
                0,
                &sequence(&[
                    exile(top_of_library(&you(), 1)),
                    Effect::DealDamage {
                        to: Recipients::target(vellum_card::SpecIx::new(0)),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
            ),
            permit_cast(
                you(),
                Objects::ExiledThisWay,
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // One target of one player, so no order is asked: XMage and Forge ask none either.
        Scenario::new("Soulfire Eruption deals the exiled card's mana value and lets you cast it")
            .interaction(&[Card::HillGiant])
            .battlefield(P0, &[Card::Mountain; 13])
            .hand(P0, &[Card::SoulfireEruption])
            .library(P0, &[Card::HillGiant])
            .actions(&[
                ME.casts(Card::SoulfireEruption),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
                ME.casts(Card::HillGiant),
                Resolve,
                ME.controls(Card::HillGiant, 1),
            ]),
    ];
}
