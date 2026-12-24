// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossway Troublemakers {5}{B}
//! Creature — Vampire, 5/5
//!
//! Attacking Vampires you control have deathtouch and lifelink. (Any amount of damage they deal to
//! a creature is enough to destroy it. Damage dealt by those creatures also causes their controller
//! to gain that much life.)
//! Whenever a Vampire you control dies, you may pay 2 life. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VAMPIRE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrosswayTroublemakers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
        }),
        Ability::triggered(&VAMPIRE_DIES).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
