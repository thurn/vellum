// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayta, Trainer Prodigy {R}{G}{W}
//! Legendary Creature — Human Warrior, 1/5
//!
//! Haste
//! {2}{G}, {T}: Target creature you control fights another target creature. This ability costs {2}
//! less to activate if it targets two creatures you control.
//! If a creature you control being dealt damage causes a triggered ability of a permanent you
//! control to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaytaTrainerProdigy
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::creature().distinct(),
            ])
            .effect(&fight(target(), nth_target(1)))
            .costs_less_if_all_targets(mana("{2}"), &creature_you_control()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(yours()),
                cause: TriggerCause::DamageToYourCreature,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
