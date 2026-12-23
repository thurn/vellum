// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Work {1}{R}{G}
//! Enchantment
//!
//! Whenever you attack a player with one or more creatures with power 4 or greater, draw a card.
//! Exhaust — {4}: Earthbend 4. Activate only during your turn. (Target land you control becomes a
//! 0/0 creature with haste that's still a land. Put four +1/+1 counters on it. When it dies or is
//! exiled, return it to the battlefield tapped. Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterWork
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            Declared::ANY.at_player(),
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{4}")))
            .exhaust()
            .only_if(&Condition::TurnOf(Players::You))
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(4))),
    ])
    .card();
