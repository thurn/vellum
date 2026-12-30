// Generated from the card store by `just card header`: notes go below the end marker.
//! Cybermat {2}
//! Artifact Creature — Robot, 2/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! Whenever this creature attacks and isn't blocked, it gets +X/+0 until end of turn, where X is
//! the number of attacking artifact creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cybermat
    .keywords(Keywords::SKULK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
