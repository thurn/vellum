// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Spider {G}
//! Creature — Spider, 1/1
//!
//! Deathtouch
//! Whenever this creature attacks, target legendary creature you control gains deathtouch until end
//! of turn.
// End of the generated card header.
// Provisional (unread 32226226e1a3, rulings, ui): `just set debt` says what is left to settle.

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
