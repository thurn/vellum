// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Wasteland {2}{R}
//! Enchantment
//!
//! Skip your draw step.
//! At the beginning of your upkeep, exile the top two cards of your library. You may play those
//! cards this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildWasteland
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
