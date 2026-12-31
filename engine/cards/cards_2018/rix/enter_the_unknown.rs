// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the Unknown {G}
//! Sorcery
//!
//! Target creature you control explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back
//! or put it into your graveyard.)
//! You may play an additional land this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheUnknown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            explore(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature told to explore by a sorcery triggers Wildgrowth Walker")
                .interaction(&["Wildgrowth Walker"])
                .seed(0)
                .battlefield(P0, &["Wildgrowth Walker", "Forest"])
                .library(P0, &[])
                .hand(P0, &["Enter the Unknown"])
                .actions(&[
                    Action::cast(P0, "Enter the Unknown"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Wildgrowth Walker",
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 23,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Enter the Unknown"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Library,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
