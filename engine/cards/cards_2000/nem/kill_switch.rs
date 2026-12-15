// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill Switch {3}
//! Artifact
//!
//! {2}, {T}: Tap all other artifacts. They don't untap during their controllers' untap steps for as
//! long as this artifact remains tapped.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillSwitch
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            Effect::Tap(Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            })),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(Objects::Other(&Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::ARTIFACT),
                    })),
                    when: When::Never,
                },
                duration: Duration::WhileSource(SourceBound::TAPPED),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWITCH: &str = Card::KillSwitch;

    pub const SCENARIOS: &[Scenario] = &[
        // Kill Switch taps other artifacts and locks them while it stays tapped. You can't
        // choose to keep Kill Switch tapped in your untap step, so it untaps on turn 3 (while
        // your other artifact stays tapped for that step per CR 502.3), and then both other
        // artifacts untap on their controllers' next untap steps.
        Scenario::new("Kill Switch locks other artifacts until it untaps")
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .battlefield(P0, &[SWITCH, Prop::Equipment, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.activates(SWITCH, 0),
                Resolve,
                ME.tapped(SWITCH, 1),
                ME.tapped(Prop::Equipment, 1),
                THEM.tapped(Prop::Artifact, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Artifact, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(SWITCH, 0),
                ME.tapped(Card::Island, 0),
                ME.tapped(Prop::Equipment, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Artifact, 0),
                advance_to(5, TurnStep::PrecombatMain),
                ME.tapped(Prop::Equipment, 0),
            ]),
        // Artifacts that enter after Kill Switch's ability resolves are not tapped or locked,
        // and already tapped artifacts are locked too.
        Scenario::new("Kill Switch locks already tapped artifacts but not later ones")
            .battlefield(P0, &[SWITCH, Card::Island, Card::Island])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Equipment).tapped(),
                    Permanent::new(Card::Island),
                ],
            )
            .hand(P1, &[Prop::Equipment])
            .actions(&[
                ME.activates(SWITCH, 0),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Equipment, 1),
                THEM.casts(Prop::Equipment),
                Resolve,
                THEM.tapped(Prop::Equipment, 1),
            ]),
        // If Kill Switch is untapped in response, the other artifacts are tapped but not locked
        // (CR 611.2b).
        Scenario::new("Kill Switch untapped in response taps without locking")
            .interaction(&[Card::VoltaicKey])
            .battlefield(
                P0,
                &[
                    SWITCH,
                    Card::VoltaicKey,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Equipment])
            .actions(&[
                ME.activates(SWITCH, 0),
                ME.activates(Card::VoltaicKey, 0),
                ME.targets(SWITCH),
                Resolve,
                ME.tapped(SWITCH, 0),
                Resolve,
                THEM.tapped(Prop::Equipment, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Equipment, 0),
            ]),
        // If Kill Switch is untapped later by an effect, the lock ends at the next state-based
        // check.
        Scenario::new("Kill Switch untapped later ends the lock")
            .interaction(&[Card::VoltaicKey])
            .battlefield(
                P0,
                &[
                    SWITCH,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::VoltaicKey])
            .battlefield(P1, &[Prop::Equipment])
            .actions(&[
                ME.activates(SWITCH, 0),
                Resolve,
                THEM.tapped(Prop::Equipment, 1),
                ME.casts(Card::VoltaicKey),
                Resolve,
                ME.activates(Card::VoltaicKey, 0),
                ME.targets(SWITCH),
                Resolve,
                ME.tapped(SWITCH, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Equipment, 0),
            ]),
    ];
}
