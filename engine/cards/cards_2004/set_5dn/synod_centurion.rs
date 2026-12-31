// Generated from the card store by `just card header`: notes go below the end marker.
//! Synod Centurion {4}
//! Artifact Creature — Construct, 4/4
//!
//! When you control no other artifacts, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 245ec2eec30f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynodCenturion
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            yours(),
        ])))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The state holds only between the exile and the return, and the ability has no intervening
        // "if" that would ask about it again (see CR 603.8).
        Scenario::new("Synod Centurion is sacrificed after Cloudshift returns the other artifact")
            .interaction(&["Cloudshift", "Bottle Gnomes"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Plains", "Bottle Gnomes", "Synod Centurion"])
            .hand(P0, &["Cloudshift"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Cloudshift"),
                Action::choose(P0, DecisionKind::Target, "Bottle Gnomes"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Bottle Gnomes",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Cloudshift"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Synod Centurion"),
                    count: 1,
                }),
            ]),
    ];
}
