// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Fleet Captain {1}{B}
//! Creature — Human Pirate, 2/1
//!
//! Menace
//! Whenever this creature attacks, if you control another nontoken Pirate, you may pay {2}. If you
//! do, create a 2/2 black Pirate creature token with menace.
// End of the generated card header.
// Phase draft 12823bbe986c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fathom Fleet Captain
static PIRATE: CardDef = Token::PirateToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::FathomFleetCaptain
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Not(&Filter::Token),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &create_tokens(you(), &PIRATE, 1)),
        ]))])
    .card()
    .creating(&[&PIRATE]);
