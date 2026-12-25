// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctuary Raptor {3}
//! Artifact Creature — Bird, 2/1
//!
//! Flying
//! Whenever this creature attacks, if you control three or more tokens, this creature gets +2/+0
//! and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread a83eb282d424, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctuaryRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Token,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
