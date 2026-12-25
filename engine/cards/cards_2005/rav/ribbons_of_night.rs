// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribbons of Night {4}{B}
//! Sorcery
//!
//! Ribbons of Night deals 4 damage to target creature and you gain 4 life. If {U} was spent to cast
//! this spell, draw a card.
// End of the generated card header.
// Provisional (unread a1b0337d9403, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RibbonsOfNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            gain_life(you(), 4),
            if_then(Condition::SpentMana(mana("{U}")), &draw(you(), 1)),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();
