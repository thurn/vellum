// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Beverly Crusher {2}{W}
//! Legendary Creature — Human Doctor, 2/2
//!
//! If you gaining life causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
//! Whenever you gain life, put a +1/+1 counter on Dr. Crusher.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you gaining life causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time."
static TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(yours()),
        cause: TriggerCause::YouGainLife,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DrBeverlyCrusher
    .abilities(&[
        Ability::rule_change(&TRIGGERS_AGAIN),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTOR: &str = Card::DrBeverlyCrusher;
    const NECTAR: &str = Card::SacredNectar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One life gain triggers Dr. Crusher's own ability twice")
                .interaction(&[NECTAR])
                .battlefield(P0, &[DOCTOR, Card::Plains, Card::Plains])
                .hand(P0, &[NECTAR])
                .actions(&[
                    ME.casts(NECTAR),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.life(24),
                    ME.counters(DOCTOR, CounterKind::PlusOne, 2),
                ]),
        ];
}
