// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbalest Engineers {1}{R}{G}
//! Creature — Human Artificer, 2/2
//!
//! When this creature enters, choose one —
//! • This creature deals 1 damage to any target.
//! • Put a +1/+1 counter on target creature. It gains trample and haste until end of turn.
//! • Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be
//! spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 2c48d928e62c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::ArbalestEngineers
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&deal_damage_to_any_target(1), &[TargetSpec::any_target()]),
            Mode::new(
                &sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(
                            Keywords::TRAMPLE.union(Keywords::HASTE),
                        )],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::creature()],
            ),
            Mode::new(&create_tapped_tokens(you(), &POWERSTONE, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&POWERSTONE]);
