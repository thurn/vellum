// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewer Nemesis {3}{B}
//! Creature — Horror, */*
//!
//! As this creature enters, choose a player.
//! Sewer Nemesis's power and toughness are each equal to the number of cards in the chosen player's
//! graveyard.
//! Whenever the chosen player casts a spell, that player mills a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_GRAVEYARD: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::Chosen,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::SewerNemesis
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CHOSEN_GRAVEYARD, &CHOSEN_GRAVEYARD)],
        }),
        Ability::triggered(
            &const { Trigger::casts(each_player(), Filter::Whose(&Players::Chosen)) },
        )
        .effect(&mill(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
