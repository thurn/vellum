// Generated from the card store by `just card header`: notes go below the end marker.
//! Heidar, Rimewind Master {4}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {2}, {T}: Return target permanent to its owner's hand. Activate only if you control four or more
//! snow permanents.
// End of the generated card header.
// Phase draft 0130d9a5961c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeidarRimewindMaster
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Supertypes(Supertypes::SNOW),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target()))],
    )
    .card();
