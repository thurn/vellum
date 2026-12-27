// Generated from the card store by `just card header`: notes go below the end marker.
//! Batwing Brume {1}{W/B}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn if {W} was spent to cast this spell.
//! Each player loses 1 life for each attacking creature they control if {B} was spent to cast this
//! spell. (Do both if {W}{B} was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatwingBrume
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::SpentMana(mana("{W}")),
            &prevent_damage(
                Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            ),
        ),
        if_then(
            Condition::SpentMana(mana("{B}")),
            &for_each_player(
                each_player(),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Times(
                        1,
                        &Amount::Count(&permanents_controlled_by(
                            &Players::ThatPlayer,
                            Filter::All(&[Filter::Attacking, creature()]),
                        )),
                    ),
                },
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).says_condition_last().joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
