// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyzolda, the Blood Witch {1}{B}{R}
//! Legendary Creature — Human Cleric, 3/1
//!
//! {2}, Sacrifice a creature: Lyzolda deals 2 damage to any target if the sacrificed creature was
//! red. Draw a card if the sacrificed creature was black.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);

pub static CARD: CardDef = Printed::LyzoldaTheBloodWitch
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(creature())]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                if_then(
                    Condition::Is(SACRIFICED, Filter::Colors(Colors::RED)),
                    &deal_damage_to_any_target(2),
                ),
                if_then(
                    Condition::Is(SACRIFICED, Filter::Colors(Colors::BLACK)),
                    &draw(you(), 1),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
