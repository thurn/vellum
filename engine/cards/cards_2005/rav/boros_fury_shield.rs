// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Fury-Shield {2}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt by target attacking or blocking creature this
//! turn. If {R} was spent to cast this spell, Boros Fury-Shield deals damage to that creature's
//! controller equal to the creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosFuryShield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&sequence(&[
            prevent_all_combat_damage(target(), PreventSide::By),
            if_then(
                Condition::SpentMana(mana("{R}")),
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::Power(target()),
                },
            ),
        ]))])
    .card();
