// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Offering {4}{B}
//! Sorcery
//!
//! Choose an opponent. You and that player each sacrifice a creature. Each player who sacrificed a
//! creature this way draws two cards.
//! Choose an opponent. Return a creature card from your graveyard to the battlefield, then that
//! player returns a creature card from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES: Filter = Filter::Types(Types::CREATURE);

static CREATURES_OF_YOURS: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// "Each player who sacrificed a creature this way."
static SACRIFICED: Condition = Condition::Compare(
    Amount::SacrificedMatching(&CREATURES_OF_YOURS),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static SACRIFICE: Effect = sequence(&[
    sacrifice_chosen(Players::YouAndChosen, CREATURES, 1),
    draw(Players::Who(&Players::EachPlayer, &SACRIFICED), 2),
]);

/// "[Player] returns a creature card from their graveyard to the battlefield."
const fn returns_a_creature(player: Players, graveyard: &'static Players) -> Effect {
    Effect::Choice(ChoiceEffect::ReturnOneOf {
        player,
        among: cards_in(Zone::Graveyard, graveyard, Filter::Types(Types::CREATURE)),
    })
}

static RETURN: Effect = sequence(&[
    returns_a_creature(Players::You, &Players::You),
    returns_a_creature(Players::Chosen, &Players::Chosen),
]);

pub static CARD: CardDef = Printed::InfernalOffering
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::WithOpponent {
            eligible: Players::EachOpponent,
            then: &SACRIFICE,
        }),
        Effect::Choice(ChoiceEffect::WithOpponent {
            eligible: Players::EachOpponent,
            then: &RETURN,
        }),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
