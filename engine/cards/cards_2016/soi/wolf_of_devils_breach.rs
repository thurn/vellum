// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf of Devil's Breach {3}{R}{R}
//! Creature — Elemental Wolf, 5/5
//!
//! Whenever this creature attacks, you may pay {1}{R} and discard a card. If you do, this creature
//! deals damage to target creature or planeswalker equal to the discarded card's mana value.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfOfDevilsBreach
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of(mana("{1}{R}"), &[CostPart::discard(Filter::Any)]),
        ),
        if_then(
            Condition::Did,
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::ManaValue(those()),
            },
        ),
    ]))
    .recipient_first()
    .target(&TargetSpec::permanent(Filter::Types(
        Types::CREATURE.union(Types::PLANESWALKER),
    )))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
