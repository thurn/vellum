// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Dragon {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! When this creature enters, it deals damage to any target equal to twice the number of Goblins it
//! devoured.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VoraciousDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::devour(1),
        when_enters(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Times(
                2,
                &Amount::DevouredMatching(Objects::This, &Filter::Subtype(Subtype::Goblin)),
            ),
        })
        .recipient_first()
        .target(&TargetSpec::any_target()),
    ])
    .card();
