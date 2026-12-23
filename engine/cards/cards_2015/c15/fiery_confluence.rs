// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Confluence {2}{R}{R}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Fiery Confluence deals 1 damage to each creature.
//! • Fiery Confluence deals 2 damage to each opponent.
//! • Destroy target artifact.
// End of the generated card header.
// Phase draft c26fd7822969: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                        amount: Amount::Fixed(1),
                    },
                    &[],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(2),
                    },
                    &[],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Types(Types::ARTIFACT),
                    )],
                ),
            ],
        )
        .repeating(),
    )])
    .card();
