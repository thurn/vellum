// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Wrath {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards.
//! Nahiri's Wrath deals damage equal to the total mana value of the discarded cards to each of up
//! to X target creatures and/or planeswalkers.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahirisWrath
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Discard)),
        })])
    .card();
