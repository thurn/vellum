// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateshaper Aspirant {4}{W}
//! Creature — Rhino Cleric, 3/4
//!
//! When this creature enters, choose one —
//! • Return target legendary card from your graveyard to your hand.
//! • Put a +1/+1 counter on target creature. It gains vigilance and indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread b4af2c408c6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateshaperAspirant
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(
                            Keywords::VIGILANCE.union(Keywords::INDESTRUCTIBLE),
                        )],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::creature()],
            ),
        ])),
    ])
    .card();
