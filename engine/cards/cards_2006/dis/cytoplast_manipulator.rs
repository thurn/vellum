// Generated from the card store by `just card header`: notes go below the end marker.
//! Cytoplast Manipulator {2}{U}{U}
//! Creature — Human Wizard Mutant, 0/0
//!
//! Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {U}, {T}: Gain control of target creature with a +1/+1 counter on it for as long as this
//! creature remains on the battlefield.
// End of the generated card header.
// Provisional (unread f7332c2a1d92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CytoplastManipulator
    .abilities(&[
        Ability::graft(2),
        Ability::graft_move(),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
    ])
    .card();
