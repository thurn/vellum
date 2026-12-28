// Generated from the card store by `just card header`: notes go below the end marker.
//! Stature, Size Shifter {U}
//! Legendary Creature — Human Hero, 1/1
//!
//! Stature can't be blocked if her power is 1 or less.
//! Power-up — {X}{U}{U}: Put X +1/+1 counters on Stature. (Activate each power-up ability only
//! once. Reduce the cost by her mana cost if she entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StatureSizeShifter
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Power(Objects::This),
            Comparison::AtMost,
            Amount::Fixed(1),
        )),
        Ability::activated(Cost::mana(mana("{X}{U}{U}")))
            .power_up()
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
