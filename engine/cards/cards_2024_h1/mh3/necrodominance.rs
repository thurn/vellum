// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrodominance {B}{B}{B}
//! Legendary Enchantment
//!
//! Skip your draw step.
//! At the beginning of your end step, you may pay any amount of life. If you do, draw that many
//! cards.
//! Your maximum hand size is five.
//! If a card or token would be put into your graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrodominance
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_any_life(you()),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: Players::You,
                    count: Amount::ThatMany,
                },
            ),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(5)),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::put_into(
            &Filter::Owned(&Players::You),
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
