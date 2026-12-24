// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Spectrum {3}{W}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Flying
//! When Doctor Spectrum enters, choose one —
//! • Create a 0/4 colorless Wall creature token with defender.
//! • Put a +1/+1 counter on each other Hero you control.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread d8b49e7dea70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Doctor Spectrum
static WALL: CardDef = Token::WallTokenC04.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::DoctorSpectrum
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &WALL, 1), &[]),
            Mode::new(
                &add_counters(
                    Objects::Other(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Whose(&Players::You),
                    ]))),
                    CounterKind::PlusOne,
                    1,
                ),
                &[],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
        ])),
    ])
    .card()
    .creating(&[&WALL]);
