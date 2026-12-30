// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Outcast {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! When this creature enters, choose one —
//! • Return target Aura or Equipment card with mana value 3 or less from your graveyard to the
//! battlefield.
//! • Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a
//! shield counter from it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodOutcast
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(3),
                    ]),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::Shield, 1),
                &[TargetSpec::creature()],
            ),
        ])),
    ])
    .card();
