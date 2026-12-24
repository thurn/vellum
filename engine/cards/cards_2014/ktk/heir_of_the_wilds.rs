// Generated from the card store by `just card header`: notes go below the end marker.
//! Heir of the Wilds {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! Deathtouch
//! Ferocious — Whenever this creature attacks, if you control a creature with power 4 or greater,
//! this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 60533e340bde: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeirOfTheWilds
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
