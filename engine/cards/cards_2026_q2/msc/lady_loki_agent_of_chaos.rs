// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady Loki, Agent of Chaos {5}{R}
//! Legendary Creature — God Sorcerer Villain, 5/5
//!
//! Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile
//! cards from the top of your library until you exile a nonland card. Lady Loki deals damage to
//! each opponent equal to the difference between that spell's mana value and that nonland card's
//! mana value. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LadyLokiAgentOfChaos
    .abilities(&[Ability::triggered(
        &Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
                Filter::Subtype(Subtype::Villain),
            ]),
        )
        .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&sequence(&[
        exile(Objects::TriggeredOn),
        Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &for_each_object(
                Objects::Those,
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::AbsoluteDifference(
                            &Amount::ManaValue(Objects::TriggeredOn),
                            &Amount::ManaValue(Objects::Each),
                        ),
                    },
                    may_cast_free(you(), Objects::Each),
                ]),
            ),
        },
    ]))])
    .card();
