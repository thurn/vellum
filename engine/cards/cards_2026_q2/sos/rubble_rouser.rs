// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubble Rouser {2}{R}
//! Creature — Dwarf Sorcerer, 1/4
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
//! {T}, Exile a card from your graveyard: Add {R}. When you do, this creature deals 1 damage to
//! each opponent.
// End of the generated card header.
// Provisional (unread bcee475bf94d, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubbleRouser
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::mana_then(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::exile(1, Zone::Graveyard, Filter::Any),
            ]),
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Red)),
                reflexive(Condition::Did, 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
