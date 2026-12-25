// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom Blast {2}{G}{G}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature you control. It deals damage equal to its power to up
//! to one other target creature.
// End of the generated card header.
// Provisional (unread 8ba0130a4d5f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomBlast
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).distinct(),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
