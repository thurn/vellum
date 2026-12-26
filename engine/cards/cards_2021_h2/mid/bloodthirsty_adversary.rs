// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodthirsty Adversary {1}{R}
//! Creature — Vampire, 2/2
//!
//! Haste
//! When this creature enters, you may pay {2}{R} any number of times. When you pay this cost one or
//! more times, put that many +1/+1 counters on this creature, then exile up to that many target
//! instant and/or sorcery cards with mana value 3 or less from your graveyard and copy them. You
//! may cast any number of the copies without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Carried,
};

const SPELL_CARDS: TargetSpec = TargetSpec::up_to_carried(
    TargetKind::GraveyardCard,
    Filter::All(&[
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
        yours(),
    ]),
);

pub static CARD: CardDef = Printed::BloodthirstyAdversary
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_any_times(you(), mana("{2}{R}")),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&SPELL_CARDS)
            .effect(&sequence(&[
                COUNTERS,
                exile(target()),
                may_cast_any_number_of_copies(you(), those(), &CastTerms::FREE),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
