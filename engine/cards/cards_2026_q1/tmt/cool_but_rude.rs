// Generated from the card store by `just card header`: notes go below the end marker.
//! Cool but Rude {1}{R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever you attack, you may discard a card. If you do, draw a card.
//! {1}{R}: Level 2
//! Whenever you discard a card, this Class deals 2 damage to each opponent.
//! {1}{R}: Level 3
//! When this Class becomes level 3, search your library for a card, put it into your hand, shuffle,
//! then discard a card at random.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::CoolButRude
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::level(2, Cost::mana(mana("{1}{R}"))),
        Ability::triggered(&Trigger::discards(Players::You))
            .at_class_level(2)
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            }),
        Ability::level(3, Cost::mana(mana("{1}{R}"))),
        Ability::becomes_class_level::<3>().effect(&sequence(&[
            search(you(), Filter::Any, Found::ItToHand),
            discard_at_random(you(), Amount::Fixed(1)),
        ])),
    ])
    .card();
