// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Ringers {4}{B}
//! Sorcery
//!
//! Destroy two target nonblack creatures unless either one is a color the other isn't. They can't
//! be regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBLACK_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Colors(Colors::BLACK))]);

pub static CARD: CardDef = Printed::DeadRingers
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            NONBLACK_CREATURE,
        ))
        .effect(&if_then(
            Condition::SameColors(target()),
            &destroy_without_regeneration(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RINGERS: &str = Card::DeadRingers;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dead Ringers destroys two creatures of the same color")
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenCreature])
            .hand(P0, &[RINGERS])
            .actions(&[
                ME.casts(RINGERS),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 2),
            ]),
        Scenario::new("Dead Ringers destroys neither creature when their colors differ")
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .hand(P0, &[RINGERS])
            .actions(&[
                ME.casts(RINGERS),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Dead Ringers destroys nothing once one of its two targets has left")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::ColorlessCreature,
                    Prop::ColorlessCreature,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[RINGERS])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(RINGERS),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::ColorlessCreature),
                Resolve,
                ME.controls(Prop::ColorlessCreature, 1),
                ME.has(Zone::Hand, Prop::ColorlessCreature, 1),
            ]),
    ];
}
