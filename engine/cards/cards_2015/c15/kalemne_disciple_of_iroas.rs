// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalemne, Disciple of Iroas {2}{R}{W}
//! Legendary Creature — Giant Soldier, 3/3
//!
//! Double strike, vigilance
//! Whenever you cast a creature spell with mana value 5 or greater, you get an experience counter.
//! Kalemne gets +1/+1 for each experience counter you have.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(5)]) },
);

pub static CARD: CardDef = Printed::KalemneDiscipleOfIroas
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(
            you(),
            CounterKind::Experience,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::PlayerCounters(Players::You, CounterKind::Experience),
                &Amount::PlayerCounters(Players::You, CounterKind::Experience),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
