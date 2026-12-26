// Generated from the card store by `just card header`: notes go below the end marker.
//! Tizerus Charger {2}{B}
//! Creature — Pegasus, 3/2
//!
//! Escape—{4}{B}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with your choice of a +1/+1 counter or a flying counter on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TizerusCharger
    .abilities(&[
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_choice_of_counters(&[
            CounterKind::PlusOne,
            CounterKind::Flying,
        ]))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{B}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARGER: &str = Card::TizerusCharger;

    /// P0 casts Tizerus Charger from the graveyard for its escape cost.
    const ESCAPE: Action = Action::Cast {
        player: P0,
        card: CHARGER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn escaping(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(
                P0,
                &[
                    CHARGER,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        escaping("Tizerus Charger escapes with the flying counter chosen").actions(&[
            ESCAPE,
            Resolve,
            ME.chooses_counter(CounterKind::Flying),
            ME.counters(CHARGER, CounterKind::Flying, 1),
            ME.counters(CHARGER, CounterKind::PlusOne, 0),
        ]),
        escaping("Tizerus Charger escapes with the +1/+1 counter chosen").actions(&[
            ESCAPE,
            Resolve,
            ME.chooses_counter(CounterKind::PlusOne),
            ME.pt(CHARGER, 4, 3),
        ]),
    ];
}
