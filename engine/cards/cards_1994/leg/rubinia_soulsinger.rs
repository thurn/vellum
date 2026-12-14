// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubinia Soulsinger {2}{G}{W}{U}
//! Legendary Creature — Faerie, 2/3
//!
//! You may choose not to untap Rubinia Soulsinger during your untap step.
//! {T}: Gain control of target creature for as long as you control Rubinia Soulsinger and Rubinia
//! Soulsinger remains tapped.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubiniaSoulsinger
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL_TAPPED),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUBINIA: &str = Card::RubiniaSoulsinger;

    /// Rubinia and a creature of the opponent's for it to take.
    const fn stolen(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[RUBINIA])
            .battlefield(P1, &[Prop::Vanilla])
    }

    pub const SCENARIOS: &[Scenario] = &[
        stolen("Rubinia Soulsinger kept tapped keeps the creature").actions(&[
            ME.activates(RUBINIA, 1),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.controls(Prop::Vanilla, 1),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.picks_up_to(RUBINIA),
            ME.tapped(RUBINIA, 1),
            ME.controls(Prop::Vanilla, 1),
            THEM.controls(Prop::Vanilla, 0),
        ]),
        stolen("Rubinia Soulsinger untapped gives the creature back").actions(&[
            ME.activates(RUBINIA, 1),
            ME.targets(Prop::Vanilla),
            Resolve,
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.done_picking(),
            ME.tapped(RUBINIA, 0),
            THEM.controls(Prop::Vanilla, 1),
        ]),
        // Leaving the battlefield ends the duration: "If Rubinia Soulsinger leaves the
        // battlefield, you no longer control it".
        Scenario::new("Rubinia Soulsinger leaving gives the creature back")
            .battlefield(P0, &[RUBINIA])
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(RUBINIA, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(RUBINIA),
                ME.has(Zone::Hand, RUBINIA, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // "If Rubinia Soulsinger stops being tapped before its ability resolves ... you won't
        // gain control of the targeted creature at all."
        Scenario::new("Rubinia Soulsinger untapped in response steals nothing")
            .interaction(&[Card::QuirionRanger])
            .battlefield(P0, &[RUBINIA, Card::QuirionRanger, Card::Forest])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RUBINIA, 1),
                ME.targets(Prop::Vanilla),
                ME.activates(Card::QuirionRanger, 0),
                ME.targets(RUBINIA),
                Resolve,
                ME.tapped(RUBINIA, 0),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // Untapping it after the ability resolved ends the control at once.
        Scenario::new("Rubinia Soulsinger untapped by an effect gives the creature back")
            .interaction(&[Card::QuirionRanger])
            .battlefield(P0, &[RUBINIA, Card::QuirionRanger, Card::Forest])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RUBINIA, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.activates(Card::QuirionRanger, 0),
                ME.targets(RUBINIA),
                Resolve,
                ME.tapped(RUBINIA, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
