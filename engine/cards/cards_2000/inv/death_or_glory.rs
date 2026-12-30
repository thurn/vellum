// Generated from the card store by `just card header`: notes go below the end marker.
//! Death or Glory {4}{W}
//! Sorcery
//!
//! Separate all creature cards in your graveyard into two piles. Exile the pile of an opponent's
//! choice and return the other to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathOrGlory
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Opponent),
        Effect::Choice(ChoiceEffect::SeparateObjects {
            objects: cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ),
            separator: Players::You,
            chooser: Players::Chosen,
            chosen_zone: Zone::Exile,
            chosen_under_chooser: false,
            other_zone: Zone::Battlefield,
        }),
    ]))])
    .card();
