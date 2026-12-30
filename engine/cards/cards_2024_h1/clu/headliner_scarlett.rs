// Generated from the card store by `just card header`: notes go below the end marker.
//! Headliner Scarlett {3}{R}
//! Legendary Creature — Human Warlock, 3/3
//!
//! Haste
//! When Headliner Scarlett enters, creatures target player controls can't block this turn.
//! At the beginning of your upkeep, exile the top card of your library face down. You may look at
//! and play that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadlinerScarlett
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&change_rule(
            &RuleChange {
                players: target_player(),
                what: Governed::Block(permanents(creature_you_control())),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))
        .target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::ExileFaceDownSeenBy {
                cards: top_of_library(&you(), 1),
                viewer: you(),
            }),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
