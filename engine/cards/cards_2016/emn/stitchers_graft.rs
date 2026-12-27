// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitcher's Graft {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3.
//! Whenever equipped creature attacks, it doesn't untap during its controller's next untap step.
//! Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchersGraft
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&skip_next_untap(that_card())),
        // "That permanent" only if you still control it (CR 701.21a: a player can't sacrifice a
        // permanent they don't control).
        Ability::triggered(&Trigger::becomes_unattached(vellum_card::Subject::This)).effect(
            &if_then(
                Condition::Is(Objects::TriggeredOn, yours()),
                &sacrifice(Objects::TriggeredOn),
            ),
        ),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRAFT: &str = Card::StitchersGraft;
    const FIRST: &str = Prop::Vanilla;
    const SECOND: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Equipping another creature unattaches it from the first one.
        Scenario::new("Moving Stitcher's Graft sacrifices the creature it left")
            .battlefield(
                P0,
                &[
                    GRAFT,
                    FIRST,
                    SECOND,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.activates(GRAFT, 3),
                ME.targets(FIRST),
                Resolve,
                ME.activates(GRAFT, 3),
                ME.targets(SECOND),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, FIRST, 1),
                ME.has(Zone::Battlefield, SECOND, 1),
                ME.pt(SECOND, 5, 5),
            ]),
        // You can't sacrifice a creature that another player controls by then.
        Scenario::new("Stitcher's Graft leaves a creature that an opponent took")
            .battlefield(
                P0,
                &[
                    GRAFT,
                    FIRST,
                    SECOND,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Card::ControlMagic])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Island])
            .interaction(&[Card::ControlMagic])
            .actions(&[
                ME.activates(GRAFT, 3),
                ME.targets(FIRST),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ControlMagic),
                THEM.targets(FIRST),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                // The creature the opponent took is no longer a legal target.
                ME.activates(GRAFT, 3),
                Resolve,
                Resolve,
                // Zone counts go by owner.
                ME.has(Zone::Battlefield, FIRST, 1),
                ME.has(Zone::Graveyard, FIRST, 0),
                ME.pt(SECOND, 5, 5),
            ]),
    ];
}
