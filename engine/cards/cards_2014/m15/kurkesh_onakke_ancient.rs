// Generated from the card store by `just card header`: notes go below the end marker.
//! Kurkesh, Onakke Ancient {2}{R}{R}
//! Legendary Creature — Ogre Spirit, 4/3
//!
//! Whenever you activate an ability of an artifact, if it isn't a mana ability, you may pay {R}. If
//! you do, copy that ability. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KurkeshOnakkeAncient
    .abilities(&[Ability::triggered(&Trigger::activates_ability_of(
        you(),
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{R}")),
        if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
