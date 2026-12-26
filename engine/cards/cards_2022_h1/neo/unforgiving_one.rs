// Generated from the card store by `just card header`: notes go below the end marker.
//! Unforgiving One {2}{B}
//! Creature — Spirit, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, return target creature card with mana value X or less from your
//! graveyard to the battlefield, where X is the number of modified creatures you control.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Unforgiving One returns a creature no dearer than your modified creatures",
    )
    .permanents(
        P0,
        &[
            Permanent::new(Card::UnforgivingOne).counters(CounterKind::PlusOne, 1),
            Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1),
        ],
    )
    .graveyard(P0, &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier])
    .actions(&[
        ME.attacks_with(Card::UnforgivingOne),
        ME.done_attacking(),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.controls(Prop::Vanilla, 2),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ME.has(Zone::Graveyard, Prop::Flier, 1),
    ])];
}
