// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Spider {G}
//! Creature — Spider, 1/1
//!
//! Deathtouch
//! Whenever this creature attacks, target legendary creature you control gains deathtouch until end
//! of turn.
// End of the generated card header.
// Phase draft 32226226e1a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirkwoodSpider
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .card();
