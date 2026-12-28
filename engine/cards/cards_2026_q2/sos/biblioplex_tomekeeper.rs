// Generated from the card store by `just card header`: notes go below the end marker.
//! Biblioplex Tomekeeper {4}
//! Artifact Creature — Construct, 3/4
//!
//! When this creature enters, choose up to one —
//! • Target creature becomes prepared. (Only creatures with prepare spells can become prepared.)
//! • Target creature becomes unprepared.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiblioplexTomekeeper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::up_to(&Amount::Fixed(1), 2),
            &[
                Mode::new(&prepare(target()), &[TargetSpec::creature()]),
                Mode::new(&unprepare(target()), &[TargetSpec::creature()]),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::BiblioplexTomekeeper;
    const EATER_CARD: &str = Card::AdventurousEaterHaveABite;
    const EATER: &str = "Adventurous Eater";
    const BITE: &str = "Have a Bite";
    const SWAMP: &str = Card::Swamp;
    const OTHER: &str = Prop::Vanilla;
    const PREPARE: Pick = Pick::Number { n: 0 };
    const UNPREPARE: Pick = Pick::Number { n: 1 };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Biblioplex Tomekeeper prepares a creature with a prepare spell")
            .interaction(&[EATER_CARD])
            .hand(P0, &[CARD_NAME])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, EATER_CARD])
            .actions(&[
                ME.has(Zone::Exile, BITE, 0),
                ME.casts(CARD_NAME),
                Resolve,
                ME.answers(DecisionKind::Mode, PREPARE),
                ME.targets(EATER),
                Resolve,
                ME.has(Zone::Exile, BITE, 1),
                ME.casts_face(BITE, FaceIx::BACK),
                ME.targets(EATER),
                Resolve,
                ME.pt(EATER, 4, 3),
                ME.life(21),
            ]),
        Scenario::new("Biblioplex Tomekeeper unprepares a prepared creature")
            .interaction(&[EATER_CARD])
            .hand(P0, &[EATER_CARD, CARD_NAME])
            .battlefield(P0, &[SWAMP; 8])
            .actions(&[
                ME.casts(EATER),
                Resolve,
                ME.has(Zone::Exile, BITE, 1),
                ME.casts(CARD_NAME),
                Resolve,
                ME.answers(DecisionKind::Mode, UNPREPARE),
                ME.targets(EATER),
                Resolve,
                ME.has(Zone::Exile, BITE, 0),
            ]),
        Scenario::new("Biblioplex Tomekeeper can choose no mode")
            .interaction(&[EATER_CARD])
            .hand(P0, &[EATER_CARD, CARD_NAME])
            .battlefield(P0, &[SWAMP; 8])
            .actions(&[
                ME.casts(EATER),
                Resolve,
                ME.casts(CARD_NAME),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Action::assert(Assertion::Stack { count: 0 }),
                ME.has(Zone::Exile, BITE, 1),
            ]),
        Scenario::new("Preparing a prepared creature leaves it with just one spell copy")
            .interaction(&[EATER_CARD])
            .hand(P0, &[EATER_CARD, CARD_NAME])
            .battlefield(P0, &[SWAMP; 8])
            .actions(&[
                ME.casts(EATER),
                Resolve,
                ME.casts(CARD_NAME),
                Resolve,
                ME.answers(DecisionKind::Mode, PREPARE),
                ME.targets(EATER),
                Resolve,
                ME.has(Zone::Exile, BITE, 1),
            ]),
        Scenario::new("A creature without a prepare spell cannot become prepared")
            .hand(P0, &[CARD_NAME])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, OTHER])
            .actions(&[
                ME.casts(CARD_NAME),
                Resolve,
                ME.answers(DecisionKind::Mode, PREPARE),
                ME.targets(OTHER),
                Resolve,
                ME.has_cards(Zone::Exile, 0),
                ME.controls(OTHER, 1),
            ]),
    ];
}
