// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Scuta {3}{B}
//! Creature — Phyrexian Zombie, 3/3
//!
//! Kicker—Pay 3 life. (You may pay 3 life in addition to any other costs as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianScuta
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::Life(3)],
    }])
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCUTA: &str = Card::PhyrexianScuta;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SCUTA,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn scuta(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[SCUTA])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
    }

    pub const SCENARIOS: &[Scenario] = &[
        scuta("kicked for 3 life, it enters with two counters").actions(&[
            KICKED,
            ME.life(17),
            Resolve,
            ME.counters(SCUTA, CounterKind::PlusOne, 2),
            ME.pt(SCUTA, 5, 5),
        ]),
        scuta("not kicked, it costs no life and enters with no counters").actions(&[
            ME.casts(SCUTA),
            ME.life(20),
            Resolve,
            ME.counters(SCUTA, CounterKind::PlusOne, 0),
            ME.pt(SCUTA, 3, 3),
        ]),
    ];
}
