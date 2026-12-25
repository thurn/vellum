// Generated from the card store by `just card header`: notes go below the end marker.
//! Distant Melody {3}{U}
//! Sorcery
//!
//! Choose a creature type. Draw a card for each permanent you control of that type.
// End of the generated card header.
// Provisional (unread eb9972aa196d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistantMelody
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
        },
    ]))])
    .card();
