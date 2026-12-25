// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri's Ambush {R}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. Then that creature deals damage equal to its
//! power to target creature or planeswalker you don't control.
// End of the generated card header.
// Provisional (unread 63cccfa14f17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DomrisAmbush
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
