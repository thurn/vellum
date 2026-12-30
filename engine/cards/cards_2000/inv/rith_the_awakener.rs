// Generated from the card store by `just card header`: notes go below the end marker.
//! Rith, the Awakener {3}{R}{G}{W}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Rith deals combat damage to a player, you may pay {2}{G}. If you do, choose a color,
//! then create a 1/1 green Saproling creature token for each permanent of that color.
// End of the generated card header.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::RithTheAwakener
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{G}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    Effect::LinkChosen,
                    create_tokens_arriving(
                        you(),
                        &SAPROLING,
                        Amount::Count(&permanents(Filter::Chosen(ChosenKind::Color))),
                        Arrival::NONE,
                    ),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
