// Generated from the card store by `just card header`: notes go below the end marker.
//! Preyseizer Dragon {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
//! Whenever this creature attacks, it deals damage to any target equal to the number of +1/+1
//! counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PreyseizerDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::devour(2),
        Ability::triggered(&Trigger::ATTACKS)
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();
