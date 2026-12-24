// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of the Vermin {3}{G}
//! Creature — Human Citizen, 2/2
//!
//! This creature enters with a shield counter on it. (If it would be dealt damage or destroyed,
//! remove a shield counter from it instead.)
//! Whenever this creature attacks, target creature you control has base power and toughness 4/4
//! until end of turn.
// End of the generated card header.
// Provisional (unread bb6be2ee8378, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfTheVermin
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(4),
                    &Amount::Fixed(4),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
