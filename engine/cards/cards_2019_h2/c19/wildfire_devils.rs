// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Devils {3}{R}
//! Creature — Devil, 4/2
//!
//! When this creature enters and at the beginning of your upkeep, choose a player at random. That
//! player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the
//! copy without paying its mana cost.
// End of the generated card header.

use crate::prelude::*;

static COPY_FROM_A_RANDOM_GRAVEYARD: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::PlayerAtRandom),
    choose(
        Players::Chosen,
        cards_in(Zone::Graveyard, &Players::Chosen, instant_or_sorcery()),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
    may_cast_copy_free(you(), those()),
]);

pub static CARD: CardDef = Printed::WildfireDevils
    .abilities(&[
        when_enters(&COPY_FROM_A_RANDOM_GRAVEYARD),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&COPY_FROM_A_RANDOM_GRAVEYARD)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
