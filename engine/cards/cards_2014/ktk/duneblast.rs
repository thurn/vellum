// Generated from the card store by `just card header`: notes go below the end marker.
//! Duneblast {4}{W}{B}{G}
//! Sorcery
//!
//! Choose up to one creature. Destroy the rest.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Duneblast
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseCards {
            player: you(),
            among: permanents(creature()),
            count: Amount::Fixed(1),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose),
        },
        destroy(except_those(&permanents(creature()))),
    ]))])
    .card();
