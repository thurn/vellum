// Generated from the card store by `just card header`: notes go below the end marker.
//! Rohgahh of Kher Keep {2}{B}{B}{R}{R}
//! Legendary Creature — Kobold, 5/5
//!
//! At the beginning of your upkeep, you may pay {R}{R}{R}. If you don't, tap Rohgahh and all
//! creatures named Kobolds of Kher Keep, then an opponent gains control of them.
//! Creatures you control named Kobolds of Kher Keep get +2/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KOBOLDS: Filter = Filter::Named("Kobolds of Kher Keep");

const TAKEN: Objects = permanents(Filter::AnyOf(&[
    Filter::OneOf(&Objects::This),
    Filter::All(&[Filter::Types(Types::CREATURE), KOBOLDS]),
]));

pub static CARD: CardDef = Printed::RohgahhOfKherKeep
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(you(), Cost::mana(mana("{R}{R}{R}"))),
            if_then(
                Condition::Not(&if_you_do()),
                &sequence(&[
                    Effect::Tap(TAKEN),
                    choose_value(you(), ChosenKind::Opponent),
                    modify(
                        TAKEN,
                        &[Modification::ControlBy(&Players::Chosen)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
                KOBOLDS,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
