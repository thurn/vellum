// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavation Technique {3}{W}
//! Sorcery
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it. Players may choose new targets for their copies.)
//! Destroy target nonland permanent. Its controller creates two Treasure tokens.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ExcavationTechnique
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(Players::ControllerOf(target()), &TREASURE, 2),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const TECHNIQUE: &str = Card::ExcavationTechnique;

    pub const SCENARIOS: &[Scenario] = &[
        // P0 copies the spell onto the Bears, and the opponent copies it onto P0's Sambar, so
        // the two copies and the spell destroy three permanents, and each destroyed
        // permanent's controller gets two Treasures.
        Scenario::new("Excavation Technique demonstrated: each player's copy destroys a permanent")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .hand(P0, &[TECHNIQUE])
            .actions(&[
                ME.casts(TECHNIQUE),
                ME.targets(Prop::Flier),
                Resolve,
                ME.yes(),
                ME.targets(Prop::GreenCreature),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                ME.controls(TREASURE_TOKEN, 2),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Flier, 0),
                THEM.controls(TREASURE_TOKEN, 4),
                ME.has(Zone::Graveyard, TECHNIQUE, 1),
            ]),
        // Declined: no copy, and no opponent is asked to copy it.
        Scenario::new("Excavation Technique not demonstrated destroys one permanent")
            .battlefield(P0, &[Card::Plains; 4])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .hand(P0, &[TECHNIQUE])
            .actions(&[
                ME.casts(TECHNIQUE),
                ME.targets(Prop::Flier),
                Resolve,
                ME.no(),
                stack(1),
                Resolve,
                THEM.controls(Prop::Flier, 0),
                THEM.controls(Prop::GreenCreature, 1),
                THEM.controls(TREASURE_TOKEN, 2),
                ME.controls(TREASURE_TOKEN, 0),
            ]),
        // P0 destroys its own Elk for two Treasures, each sacrificed for one mana of any color:
        // with the last Plains they pay {1}{W}{W} for the Geist.
        Scenario::new("Excavation Technique's Treasures pay for a white spell")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[TECHNIQUE, Prop::Flier])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.no(),
                Resolve,
                ME.controls(TREASURE_TOKEN, 2),
                ME.casts(Prop::Flier),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.controls(TREASURE_TOKEN, 0),
            ]),
        // A regenerated creature is not destroyed, but its controller still creates the
        // Treasures.
        Scenario::new("Excavation Technique on a regenerating creature still makes Treasures")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[TECHNIQUE, Card::DeathWard])
            .actions(&[
                ME.casts(Card::DeathWard),
                Resolve,
                ME.casts(TECHNIQUE),
                Resolve,
                ME.no(),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 1),
                ME.controls(TREASURE_TOKEN, 2),
            ]),
        // Demonstrate triggers only on the cast of its own spell: the opponent's Counterspell,
        // cast while the Technique is on the stack, triggers nothing, and counters it.
        Scenario::new(
            "Another spell cast while Excavation Technique is on the stack is no demonstrate",
        )
        .battlefield(P0, &[Card::Plains; 4])
        .battlefield(
            P1,
            &[Prop::Flier, Prop::GreenCreature, Card::Island, Card::Island],
        )
        .hand(P0, &[TECHNIQUE])
        .hand(P1, &[Prop::Instant])
        .actions(&[
            ME.casts(TECHNIQUE),
            ME.targets(Prop::Flier),
            Resolve,
            ME.no(),
            THEM.casts(Prop::Instant),
            ME.has(Zone::Graveyard, TECHNIQUE, 1),
            THEM.controls(Prop::Flier, 1),
        ]),
    ];
}
