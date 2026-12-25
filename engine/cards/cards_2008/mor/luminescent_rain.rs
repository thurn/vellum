// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminescent Rain {2}{G}
//! Instant
//!
//! Choose a creature type. You gain 2 life for each permanent you control of that type.
// End of the generated card header.
// Provisional (unread ea79739c8052, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuminescentRain
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]))),
            ),
        },
    ]))])
    .card();
