// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Gilded Guardian {2/W}{2/U}{2/B}{2/R}{2/G}
//! Legendary Artifact Creature — Golem, 5/5
//!
//! Vigilance, trample
//! When Karn enters, draw a card for each color among other artifacts you control.
// End of the generated card header.
// Provisional (unread 9968e5085776, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnGildedGuardian
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(
            Quality::Color,
            &Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        ),
    })])
    .card();
