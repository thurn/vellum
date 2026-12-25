// Generated from the card store by `just card header`: notes go below the end marker.
//! Abomination of Llanowar {1}{B}{G}
//! Legendary Creature — Elf Horror, */*
//!
//! Vigilance; menace (This creature can't be blocked except by two or more creatures.)
//! Abomination of Llanowar's power and toughness are each equal to the number of Elves you control
//! plus the number of Elf cards in your graveyard.
// End of the generated card header.
// Provisional (unread 3016743c366c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbominationOfLlanowar
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Elf),
                )),
            ),
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Elf),
                )),
            ),
        )],
    })])
    .card();
