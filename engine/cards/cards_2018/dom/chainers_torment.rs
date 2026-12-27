// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainer's Torment {3}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — This Saga deals 2 damage to each opponent and you gain 2 life.
//! III — Create an X/X black Nightmare Horror creature token, where X is half your life total,
//! rounded up. It deals X damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chainer's Torment
use vellum_card::SizedTokens;
static NIGHTMARE_HORROR: CardDef = Token::NightmareHorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_NIGHTMARE_HORROR: SizedTokens = SizedTokens {
    player: you(),
    token: &NIGHTMARE_HORROR,
    count: Amount::Fixed(1),
    size: Amount::Half {
        of: &Amount::Life(Players::You),
        round_up: true,
    },
};

pub static CARD: CardDef = Printed::ChainersTorment
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
            gain_life(you(), 2),
        ])),
        Ability::chapter(3).where_x().effect(&sequence(&[
            Effect::CreateSizedTokens(&SIZED_NIGHTMARE_HORROR),
            // "It" is the token, and its X was settled as it was made.
            damage_from(those(), &Recipients::Players(you()), Amount::X),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card()
    .creating(&[&NIGHTMARE_HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
