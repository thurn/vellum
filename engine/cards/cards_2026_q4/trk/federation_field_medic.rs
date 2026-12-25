// Generated from the card store by `just card header`: notes go below the end marker.
//! Federation Field Medic {3}{W}
//! Creature — Human Doctor, 3/2
//!
//! Vigilance
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on target creature. It gains vigilance until end of turn.
//! • Draw a card if you control a permanent with a counter on it.
// End of the generated card header.
// Provisional (unread 1091929cbfe1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FederationFieldMedic
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::VIGILANCE)],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &if_then(
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                            with_any_counter(),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &draw(you(), 1),
                ),
                &[],
            ),
        ])),
    ])
    .card();
