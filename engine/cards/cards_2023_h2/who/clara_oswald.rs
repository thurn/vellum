// Generated from the card store by `just card header`: notes go below the end marker.
//! Clara Oswald {6}
//! Legendary Creature — Human Advisor, 2/6
//!
//! Impossible Girl — If Clara Oswald is your commander, choose a color before the game begins.
//! Clara Oswald is the chosen color.
//! If a triggered ability of a Doctor you control triggers, that ability triggers an additional
//! time.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClaraOswald
    .abilities(&[
        Ability::choose_commander_color(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Doctor),
                ])),
                cause: TriggerCause::Any,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(0, "Impossible Girl")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLARA: &str = Card::ClaraOswald;
    const NURSE: &str = Card::NightNurseHealerOfHeroes;
    const PYROCLASM: &str = Card::Pyroclasm;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] = &[
        // Each of the two triggers is on the stack by itself, so each has its own target.
        Scenario::new("Clara Oswald has a Doctor's ability trigger twice, with a target for each")
            .interaction(&[NURSE, PYROCLASM, LIONS])
            .battlefield(
                P0,
                &[
                    CLARA,
                    BEARS,
                    LIONS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[PYROCLASM, NURSE])
            .actions(&[
                ME.casts(PYROCLASM),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.casts(NURSE),
                Resolve,
                ME.targets(BEARS),
                ME.targets(LIONS),
                stack(2),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Hand, LIONS, 1),
            ]),
        Scenario::new("Clara Oswald leaves an opponent's Doctor with one trigger")
            .interaction(&[NURSE, PYROCLASM])
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[CLARA])
            .battlefield(
                P1,
                &[
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[PYROCLASM, NURSE])
            .actions(&[
                THEM.casts(PYROCLASM),
                Resolve,
                THEM.casts(NURSE),
                Resolve,
                stack(1),
                Resolve,
                THEM.has(Zone::Hand, BEARS, 1),
            ]),
    ];
}
