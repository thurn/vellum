// Generated from the card store by `just card header`: notes go below the end marker.
//! Lwaxana Troi, Charming Guest {1}{R}
//! Legendary Creature — Betazoid Advisor, 2/2
//!
//! You may choose not to untap Lwaxana Troi during your untap step.
//! {2}, {T}: Choose another target creature you control. For as long as Lwaxana Troi remains
//! tapped, if a triggered ability of that creature triggers, that ability triggers an additional
//! time.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For as long as Lwaxana Troi remains tapped, if a triggered ability of that creature triggers,
/// that ability triggers an additional time."
static TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Object(target()),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::LwaxanaTroiCharmingGuest
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&Effect::ChangeRule {
                rule: &TRIGGERS_AGAIN,
                duration: Duration::WhileSource(SourceBound::TAPPED),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LWAXANA: &str = Card::LwaxanaTroiCharmingGuest;
    const PRIDEMATE: &str = Card::AjanisPridemate;
    const NECTAR: &str = Card::SacredNectar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The chosen creature's ability triggers twice while Lwaxana is tapped")
                .interaction(&[PRIDEMATE, NECTAR])
                .battlefield(
                    P0,
                    &[
                        LWAXANA,
                        PRIDEMATE,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[NECTAR])
                .actions(&[
                    ME.activates(LWAXANA, 1),
                    Resolve,
                    ME.casts(NECTAR),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.counters(PRIDEMATE, CounterKind::PlusOne, 2),
                ]),
        ];
}
