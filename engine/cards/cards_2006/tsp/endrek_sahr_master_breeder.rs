// Generated from the card store by `just card header`: notes go below the end marker.
//! Endrek Sahr, Master Breeder {4}{B}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Whenever you cast a creature spell, create X 1/1 black Thrull creature tokens, where X is that
//! spell's mana value.
//! When you control seven or more Thrulls, sacrifice Endrek Sahr.
// End of the generated card header.
// Provisional (unread b46383a4d366, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Endrek Sahr, Master Breeder
static THRULL: CardDef = Token::ThrullToken.card();

pub static CARD: CardDef = Printed::EndrekSahrMasterBreeder
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &THRULL,
            Amount::ManaValue(Objects::TriggeredOn),
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Thrull),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )))
        .effect(&sacrifice(this())),
    ])
    .card()
    .creating(&[&THRULL]);
