// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Ventmaw {4}{R}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature attacks, add {R}{R}{R}{G}{G}{G}. Until end of turn, you don't lose this
//! mana as steps and phases end.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn add_three(color: ManaColor) -> Effect {
    Effect::Mana(ManaGain::Kept {
        player: Players::You,
        color,
        amount: Amount::Fixed(3),
        until: Duration::EndOfTurn,
    })
}

pub static CARD: CardDef = Printed::SavageVentmaw
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        add_three(ManaColor::Red),
        add_three(ManaColor::Green),
    ]))])
    .card();
