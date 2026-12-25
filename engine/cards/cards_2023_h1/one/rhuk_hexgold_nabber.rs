// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhuk, Hexgold Nabber {2}{R}
//! Legendary Creature — Goblin Rebel, 2/2
//!
//! Trample, haste
//! Whenever an equipped creature you control other than Rhuk attacks or dies, you may attach all
//! Equipment attached to that creature to Rhuk.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "An equipped creature you control".
const EQUIPPED: Filter = Filter::All(&[creature(), Filter::Equipped, yours()]);

pub static CARD: CardDef = Printed::RhukHexgoldNabber
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(
        &Trigger::of(TriggerEvent::Attacks, Subject::Another(EQUIPPED))
            .also(&Trigger::of(TriggerEvent::Dies, Subject::Another(EQUIPPED))),
    )
    .effect(&may(
        you(),
        &attach(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::TriggeredOn),
            ])),
            this(),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RHUK: &str = Card::RhukHexgoldNabber;
    const BEARER: &str = Prop::Vanilla;
    const SWORD: &str = Prop::Equipment;
    const KILL: &str = Card::Murder;

    /// A death leaves the Equipment unattached before the ability resolves, so it is found by what
    /// it was attached to as the creature left.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rhuk takes the Equipment of another attacking creature")
            .battlefield(P0, &[RHUK, BEARER, SWORD, Card::Mountain])
            .actions(&[
                ME.activates(SWORD, 1),
                ME.targets(BEARER),
                Resolve,
                ME.pt(BEARER, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARER),
                ME.done_attacking(),
                stack(1),
                Resolve,
                ME.yes(),
                ME.pt(RHUK, 3, 3),
                ME.pt(BEARER, 2, 1),
            ]),
        Scenario::new("Rhuk takes the Equipment of another creature that died")
            .interaction(&[KILL])
            .battlefield(
                P0,
                &[
                    RHUK,
                    BEARER,
                    SWORD,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[KILL])
            .actions(&[
                ME.activates(SWORD, 1),
                ME.targets(BEARER),
                Resolve,
                ME.pt(BEARER, 3, 2),
                ME.casts(KILL),
                ME.targets(BEARER),
                Resolve,
                ME.has(Zone::Graveyard, BEARER, 1),
                stack(1),
                Resolve,
                ME.yes(),
                ME.pt(RHUK, 3, 3),
            ]),
    ];
}
