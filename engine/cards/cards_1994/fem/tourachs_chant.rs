// Generated from the card store by `just card header`: notes go below the end marker.
//! Tourach's Chant {1}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {B}.
//! Whenever a player puts a Forest onto the battlefield, this enchantment deals 3 damage to that
//! player unless they put a -1/-1 counter on a creature they control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef =
    Printed::TourachsChant
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}"))),
            Ability::triggered(&Trigger::of(
                TriggerEvent::PutOntoBattlefieldBy,
                Subject::A(Filter::Subtype(Subtype::Forest)),
            ))
            .effect(&sequence(&[
                may(
                    that_player(),
                    &Effect::Keyword(&KeywordEffect::Blight {
                        player: Players::ThatPlayer,
                        count: Amount::Fixed(1),
                    }),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &deal_damage_to(that_player(), 3),
                ),
            ])),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
