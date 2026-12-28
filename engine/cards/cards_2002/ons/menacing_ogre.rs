// Generated from the card store by `just card header`: notes go below the end marker.
//! Menacing Ogre {3}{R}{R}
//! Creature — Ogre, 3/3
//!
//! Trample, haste
//! When this creature enters, each player secretly chooses a number. Then those numbers are
//! revealed. Each player with the highest number loses that much life. If you are one of those
//! players, put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MenacingOgre
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerSecretlyChoosesNumber),
        if_then(
            Condition::Did,
            &add_counters(this(), CounterKind::PlusOne, 2),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OGRE: &str = Card::MenacingOgre;

    const READY: Scenario = Scenario::new("ready")
        .battlefield(P0, &[Card::Mountain; 5])
        .hand(P0, &[OGRE]);

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("The higher number costs its chooser that much life and grows the Ogre")
            .actions(&[
                ME.casts(OGRE),
                Resolve,
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(2),
                ME.life(17),
                THEM.life(20),
                ME.pt(OGRE, 5, 5),
            ]),
        READY
            .titled("An opponent with the higher number keeps the counters off the Ogre")
            .actions(&[
                ME.casts(OGRE),
                Resolve,
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(4),
                ME.life(20),
                THEM.life(16),
                ME.pt(OGRE, 3, 3),
            ]),
        READY
            .titled("Players tied for the highest number each lose that much life")
            .actions(&[
                ME.casts(OGRE),
                Resolve,
                Resolve,
                ME.chooses_number(2),
                THEM.chooses_number(2),
                ME.life(18),
                THEM.life(18),
                ME.pt(OGRE, 5, 5),
            ]),
    ];
}
