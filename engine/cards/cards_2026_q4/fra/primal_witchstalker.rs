// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Witchstalker {1}{B}{G}
//! Creature — Wolf, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, mill four cards. When you do, return target land card from your
//! graveyard to the battlefield tapped. (To mill four cards, put the top four cards of your library
//! into your graveyard.)
// End of the generated card header.
// Provisional (unread 245aea5f52e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PrimalWitchstalker
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&sequence(&[mill(you(), 4), reflexive(Condition::Did, 1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
