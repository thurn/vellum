// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleet Captain Christopher Pike {2}{U}
//! Legendary Creature — Human Officer, 0/6
//!
//! Yes — {1}, {T}: Untap two other target creatures.
//! No — {2}, {T}: Tap two other target creatures.
// End of the generated card header.
// Provisional (unread 067270f0d20f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetCaptainChristopherPike
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::exactly(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::exactly(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Yes"), FlavorWord::new(1, "No")])
    .card();
