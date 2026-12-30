// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Mystic {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Target instant or sorcery spell becomes the color of your choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianMystic
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vodalian Mystic turns an opposing instant green on the stack")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[Card::VodalianMystic])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .at(2, P1, TurnStep::PrecombatMain)
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets_player(ME),
                    ME.activates(Card::VodalianMystic, 0),
                    Resolve,
                    ME.chooses_color(Colors::GREEN),
                    THEM.colored(Zone::Stack, Card::LightningBolt, Colors::GREEN),
                    Resolve,
                    ME.life(17),
                ]),
        ];
}
