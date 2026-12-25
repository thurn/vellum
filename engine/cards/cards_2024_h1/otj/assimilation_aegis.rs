// Generated from the card store by `just card header`: notes go below the end marker.
//! Assimilation Aegis {1}{W}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, exile up to one target creature until this Equipment leaves the
//! battlefield.
//! Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains
//! attached to it, that creature becomes a copy of a creature card exiled with this Equipment.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIS_EQUIPMENT: Objects = Objects::This;

pub static CARD: CardDef = Printed::AssimilationAegis
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&exile_until_this_leaves(target())),
        Ability::triggered(&Trigger::becomes_attached(
            vellum_card::Subject::This,
            &creature(),
        ))
        .effect(&sequence(&[
            choose(
                you(),
                matching(&exiled_with_this(), creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            become_copy(
                Objects::TriggeredOn,
                those(),
                Duration::WhileAttachedToIt(&THIS_EQUIPMENT),
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
