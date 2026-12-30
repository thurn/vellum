// Generated from the card store by `just card header`: notes go below the end marker.
//! Tellah, Great Sage {3}{U}{R}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Whenever you cast a noncreature spell, create a 1/1 colorless Hero creature token. If four or
//! more mana was spent to cast that spell, draw two cards. If eight or more mana was spent to cast
//! that spell, sacrifice Tellah and it deals that much damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Tellah, Great Sage
static HERO: CardDef = Token::HeroToken.card();

const fn spent_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

pub static CARD: CardDef = Printed::TellahGreatSage
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            create_tokens(you(), &HERO, 1),
            if_then(spent_at_least(4), &draw(you(), 2)),
            if_then(
                spent_at_least(8),
                &sequence(&[
                    sacrifice(this()),
                    Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    },
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&HERO]);
