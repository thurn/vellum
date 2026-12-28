// Generated from the card store by `just card header`: notes go below the end marker.
//! Faces of the Past {2}{U}
//! Enchantment
//!
//! Whenever a creature dies, tap all untapped creatures that share a creature type with it or untap
//! all tapped creatures that share a creature type with it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNTAPPED_KIN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Tapped),
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]));

const TAPPED_KIN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]));

pub static CARD: CardDef = Printed::FacesOfThePast
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Dies,
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&one_of(&[
        Effect::Tap(UNTAPPED_KIN),
        Effect::Untap(TAPPED_KIN),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FACES: &str = Card::FacesOfThePast;
    const DYING: &str = Card::ElvishMystic;
    const KIN: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Faces of the Past taps every untapped creature that shares a type with the dead one",
    )
    .interaction(&[DYING, KIN, Card::Murder])
    .hand(P0, &[Card::Murder, Prop::Removal])
    .battlefield(
        P0,
        &[
            FACES,
            DYING,
            KIN,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .permanents(
        P1,
        &[
            Permanent::new(KIN),
            Permanent::new(Prop::Vanilla),
            Permanent::new(DYING).tapped(),
        ],
    )
    .actions(&[
        ME.casts(Card::Murder),
        ME.targets(DYING),
        Resolve,
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        ME.tapped(KIN, 1),
        THEM.controls(KIN, 1),
        THEM.controls(DYING, 1),
        ME.controls(DYING, 0),
        THEM.tapped(KIN, 1),
        THEM.tapped(DYING, 1),
        THEM.tapped(Prop::Vanilla, 0),
    ])];
}
