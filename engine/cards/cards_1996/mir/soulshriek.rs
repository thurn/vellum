// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulshriek {B}
//! Instant
//!
//! Target creature you control gets +X/+0 until end of turn, where X is the number of creature
//! cards in your graveyard. Sacrifice that creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 5c6019314d42, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulshriek
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::CREATURE),
                        )),
                        &Amount::Fixed(0),
                    )],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
