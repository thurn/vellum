// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave-In {3}{R}{R}
//! Sorcery
//!
//! You may exile a red card from your hand rather than pay this spell's mana cost.
//! Cave-In deals 2 damage to each creature and each player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaveIn
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::exile(1, Zone::Hand, Filter::Colors(Colors::RED))],
    )])
    .card();
