// Generated from the card store by `just card header`: notes go below the end marker.
//! Wharf Infiltrator {1}{U}
//! Creature — Human Horror, 1/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
//! Whenever you discard a creature card, you may pay {2}. If you do, create a 3/2 colorless Eldrazi
//! Horror creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Wharf Infiltrator
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::WharfInfiltrator
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Discards,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &create_tokens(you(), &ELDRAZI_HORROR, 1)),
        ])),
    ])
    .card()
    .creating(&[&ELDRAZI_HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
