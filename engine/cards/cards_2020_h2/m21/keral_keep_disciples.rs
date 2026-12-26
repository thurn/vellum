// Generated from the card store by `just card header`: notes go below the end marker.
//! Keral Keep Disciples {2}{R}{R}
//! Creature — Human Monk, 4/3
//!
//! Whenever you activate a loyalty ability of a Chandra planeswalker, this creature deals 1 damage
//! to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeralKeepDisciples
    .abilities(&[Ability::triggered(&Trigger::activates_loyalty(
        you(),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Subtype(Subtype::Chandra),
        ]),
    ))
    .effect(&deal_damage_to(each_opponent(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANDRA: &str = Card::ChandraNovicePyromancer;
    const JACE: &str = Card::JaceBeleren;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Keral Keep Disciples deals 1 damage before Chandra's ability resolves")
            .interaction(&[CHANDRA])
            .battlefield(P0, &[Card::KeralKeepDisciples, CHANDRA])
            .actions(&[
                ME.activates(CHANDRA, 0),
                stack(2),
                Resolve,
                THEM.life(19),
                stack(1),
            ]),
        Scenario::new("Keral Keep Disciples ignores a loyalty ability of Jace")
            .interaction(&[JACE])
            .battlefield(P0, &[Card::KeralKeepDisciples, JACE])
            .actions(&[ME.activates(JACE, 0), THEM.life(20)]),
    ];
}
