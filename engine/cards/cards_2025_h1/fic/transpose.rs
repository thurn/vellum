// Generated from the card store by `just card header`: notes go below the end marker.
//! Transpose {2}{B}
//! Instant
//!
//! Draw a card, then discard a card. You lose 1 life. If this spell was cast from your hand, create
//! a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals
//! 1 damage to each opponent."
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Transpose
static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

pub static CARD: CardDef = Printed::Transpose
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            lose_life(you(), 1),
            if_then(
                Condition::CastFrom(Objects::This, Zone::Hand),
                &create_tokens(you(), &WIZARD, 1),
            ),
        ])),
        Ability::rebound(),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[2])
        .joined(&[Join::Then, Join::Stop, Join::Stop])])
    .card()
    .creating(&[&WIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
