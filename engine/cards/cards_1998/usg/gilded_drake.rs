// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Drake {1}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! When this creature enters, exchange control of this creature and up to one target creature an
//! opponent controls. If you don't or can't make an exchange, sacrifice this creature. This ability
//! still resolves if its target becomes illegal.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GildedDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .resolves_without_targets()
        .effect(&sequence(&[
            exchange_control(this(), target()),
            if_then(Condition::Not(&if_you_do()), &sacrifice(this())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAKE: &str = Card::GildedDrake;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gilded Drake is exchanged for an opponent's creature")
            .hand(P0, &[DRAKE])
            .battlefield(P0, &[Card::Island, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(DRAKE),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                THEM.controls(DRAKE, 1),
            ]),
        Scenario::new("Gilded Drake with no creature to take is sacrificed")
            .hand(P0, &[DRAKE])
            .battlefield(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(DRAKE),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, DRAKE, 1),
            ]),
        // "This ability still resolves if its target becomes illegal."
        Scenario::new("Gilded Drake is sacrificed when its target has left")
            .hand(P0, &[DRAKE, Prop::Removal])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(DRAKE),
                Resolve,
                ME.target_count(1),
                ME.casts(Prop::Removal),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, DRAKE, 1),
            ]),
    ];
}
