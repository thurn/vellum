// Generated from the card store by `just card header`: notes go below the end marker.
//! Yorion, Sky Nomad {3}{W/U}{W/U}
//! Legendary Creature — Bird Serpent, 4/5
//!
//! Companion — Your starting deck contains at least twenty cards more than the minimum deck size.
//! (If this card is your chosen companion, you may put it into your hand from outside the game for
//! {3} as a sorcery.)
//! Flying
//! When Yorion enters, exile any number of other nonland permanents you own and control. Return
//! those cards to the battlefield at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The nonland permanents you own and control.
const YOURS: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Owned(&Players::You),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::YorionSkyNomad
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::companion_rule(&DeckRule::ExtraCards(20)),
        when_enters(&sequence(&[
            choose_any_number(
                you(),
                Objects::Other(&YOURS),
                Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
            ),
            exile(those()),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
