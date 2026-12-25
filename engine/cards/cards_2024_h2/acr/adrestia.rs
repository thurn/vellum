// Generated from the card store by `just card header`: notes go below the end marker.
//! Adrestia {3}
//! Legendary Artifact — Vehicle, 4/3
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia becomes an
//! Assassin in addition to its other types until end of turn.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Adrestia
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::CrewedThisTurnBy(&Filter::Subtype(
                Subtype::Assassin,
            )))
            .effect(&sequence(&[
                draw(you(), 1),
                modify(
                    this(),
                    &[Modification::AddSubtype(Subtype::Assassin)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::crew(1),
    ])
    .card();
