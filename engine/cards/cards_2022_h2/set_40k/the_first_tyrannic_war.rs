// Generated from the card store by `just card header`: notes go below the end marker.
//! The First Tyrannic War {2}{G}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may put a creature card from your hand onto the battlefield. If its mana cost contains
//! {X}, it enters with a number of +1/+1 counters on it equal to the number of lands you control.
//! II, III — Double the number of each kind of counter on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

static WITH_COUNTERS: PutOnto = PutOnto {
    counters: &[(CounterKind::PlusOne, LANDS)],
    ..onto_battlefield(those())
};

pub static CARD: CardDef = Printed::TheFirstTyrannicWar
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            // "If its mana cost contains {X}" asks about the permanent as it enters (the
            // 2022-10-07 ruling), so a copy effect changes the answer.
            Effect::Bring(Bring::ReturnCountedByFilter {
                put: &WITH_COUNTERS,
                only: &[(CounterKind::PlusOne, &Filter::ManaCostHasX)],
            }),
        ])),
        Ability::chapters::<2, 3>()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
