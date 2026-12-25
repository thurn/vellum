// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonized Crescendo {4}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Choose a creature type. Draw a card for each permanent you control of that type.
// End of the generated card header.
// Provisional (unread ef899ec2ded1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarmonizedCrescendo
    .keywords(Keywords::CONVOKE)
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
