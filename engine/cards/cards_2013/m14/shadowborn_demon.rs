// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowborn Demon {3}{B}{B}
//! Creature — Demon, 5/6
//!
//! Flying
//! When this creature enters, destroy target non-Demon creature.
//! At the beginning of your upkeep, if there are fewer than six creature cards in your graveyard,
//! sacrifice a creature.
// End of the generated card header.
// Phase draft 4f079730fa04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowbornDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Demon)),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::LessThan,
                Amount::Fixed(6),
            ))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
    ])
    .card();
