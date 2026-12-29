// Generated from the card store by `just card header`: notes go below the end marker.
//! Emptiness {4}{W/B}{W/B}
//! Creature — Elemental Incarnation, 3/5
//!
//! When this creature enters, if {W}{W} was spent to cast it, return target creature card with mana
//! value 3 or less from your graveyard to the battlefield.
//! When this creature enters, if {B}{B} was spent to cast it, put three -1/-1 counters on up to one
//! target creature.
//! Evoke {W/B}{W/B}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Emptiness
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{W}{W}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{B}{B}")))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 3)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{W/B}{W/B}"),
        parts: &[],
    }])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
