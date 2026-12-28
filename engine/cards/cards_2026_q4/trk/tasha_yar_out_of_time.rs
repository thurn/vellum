// Generated from the card store by `just card header`: notes go below the end marker.
//! Tasha Yar, Out of Time {1}{R}
//! Legendary Creature — Human Officer, 2/1
//!
//! Haste
//! When Tasha Yar dies, exile the top card of your library. Until the end of your next turn, you
//! may play that card.
//! {2}{R}, Exile this card from your graveyard: Create a token that's a copy of this card.
//! Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TashaYarOutOfTime
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&sequence(&[
            create_copy(you(), this()),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))]),
        Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TashaYarOutOfTime;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("the token copy is sacrificed at the end step and its death exiles a card")
        .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
        .graveyard(P0, &[SELF])
        .library(P0, &[Card::Island; 3])
        .actions(&[
            ME.activates(SELF, 1),
            Resolve,
            ME.controls(SELF, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            Resolve,
            ME.controls(SELF, 0),
            ME.has_cards(Zone::Exile, 2),
        ])];
}
