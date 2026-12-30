// Generated from the card store by `just card header`: notes go below the end marker.
//! Apple of Eden, Isu Relic {4}
//! Legendary Artifact
//!
//! {T}, Pay 4 life, Sacrifice Apple of Eden: Look at target opponent's hand and exile those cards
//! face down. You may play those cards this turn, and mana of any type can be spent to cast them.
//! Until end of turn, whenever you play a land or cast a spell this way, its owner draws a card. At
//! the beginning of the next end step, return the exiled cards to their owner's hand. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppleOfEdenIsuRelic
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Life(4),
            CostPart::SACRIFICE,
        ]))
        .as_a_sorcery()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: cards_in(Zone::Hand, &target_player(), Filter::Any),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_mana().worded_this_turn(),
            ),
            delay_with(1, those()),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::PLAYS_THIS_WAY)
            .effect(&draw(Players::OwnerOf(Objects::TriggeredOn), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
