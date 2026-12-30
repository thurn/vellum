// Generated from the card store by `just card header`: notes go below the end marker.
//! Merieke Ri Berit {W}{U}{B}
//! Legendary Creature — Human, 1/1
//!
//! Merieke Ri Berit doesn't untap during your untap step.
//! {T}: Gain control of target creature for as long as you control Merieke Ri Berit. When Merieke
//! Ri Berit leaves the battlefield or becomes untapped, destroy that creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeriekeRiBerit
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                delay_with(2, target()),
            ])),
        Ability::triggered(
            &Trigger::BECOMES_UNTAPPED
                .also(&Trigger::LEAVES.next())
                .next(),
        )
        .effect(&destroy_without_regeneration(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MERIEKE: &str = Card::MeriekeRiBerit;
    const THEIRS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the taken creature is destroyed after Merieke leaves the battlefield")
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[MERIEKE])
                .battlefield(P1, &[THEIRS, Card::Island, Card::Island, Card::Island])
                .hand(P1, &[Prop::Removal])
                .actions(&[
                    THEM.passes(),
                    ME.activates(MERIEKE, 1),
                    ME.targets(THEIRS),
                    Resolve,
                    ME.controls(THEIRS, 1),
                    THEM.casts(Prop::Removal),
                    THEM.targets(MERIEKE),
                    Resolve,
                    ME.controls(MERIEKE, 0),
                    THEM.controls(THEIRS, 1),
                    stack(1),
                    Resolve,
                    THEM.controls(THEIRS, 0),
                    THEM.has(Zone::Graveyard, THEIRS, 1),
                ]),
        ];
}
