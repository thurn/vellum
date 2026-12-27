// Generated from the card store by `just card header`: notes go below the end marker.
//! Tablet of the Guilds {2}
//! Artifact
//!
//! As this artifact enters, choose two colors.
//! Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each
//! of the chosen colors it is.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TabletOfTheGuilds
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoColors)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::ChosenColorsOf(Objects::TriggeredOn),
        }),
    ])
    .card();
