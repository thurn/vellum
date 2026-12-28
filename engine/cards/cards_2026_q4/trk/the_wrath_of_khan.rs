// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wrath of Khan {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — This Saga deals 4 damage to target creature an opponent controls. At the beginning of the
//! next combat this turn, gain control of that creature until end of turn. Untap it. It gains haste
//! until end of turn.
//! II — You may exile a card from your hand. If you do, draw a card.
//! III — Each opponent sacrifices a nontoken permanent of their choice.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWrathOfKhan
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                delay_with(3, target()),
            ])),
        Ability::chapter(2).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::chapter(3).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Not(&Filter::Token),
            1,
        )),
        Ability::triggered(
            &Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer).next_this_turn(),
        )
        .effect(&sequence(&[
            modify(
                carried_object(),
                &[Modification::Control],
                Duration::EndOfTurn,
            ),
            Effect::Untap(carried_object()),
            modify(
                carried_object(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
