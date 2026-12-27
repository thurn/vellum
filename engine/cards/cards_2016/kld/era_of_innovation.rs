// Generated from the card store by `just card header`: notes go below the end marker.
//! Era of Innovation {1}{U}
//! Enchantment
//!
//! Whenever an artifact or Artificer you control enters, you may pay {1}. If you do, you get {E}{E}
//! (two energy counters).
//! Pay six {E}, Sacrifice this enchantment: Draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Subtype(Subtype::Artificer),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::EraOfInnovation
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &add_player_counters(you(), CounterKind::Energy, 2),
            ),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::PayCounters(CounterKind::Energy, 6),
            CostPart::SACRIFICE,
        ]))
        .effect(&draw(you(), 3)),
    ])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
