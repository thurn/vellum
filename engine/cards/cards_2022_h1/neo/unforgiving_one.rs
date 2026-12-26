// Generated from the card store by `just card header`: notes go below the end marker.
//! Unforgiving One {2}{B}
//! Creature — Spirit, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, return target creature card with mana value X or less from your
//! graveyard to the battlefield, where X is the number of modified creatures you control.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.

use crate::prelude::*;

const MODIFIED_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Modified,
]));

pub static CARD: CardDef = Printed::UnforgivingOne
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&MODIFIED_CREATURES)),
                ),
            ]),
        ))
        .effect(&return_to_battlefield(target()))
        .where_x()])
    .card();
