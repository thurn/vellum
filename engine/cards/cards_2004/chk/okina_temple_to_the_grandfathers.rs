// Generated from the card store by `just card header`: notes go below the end marker.
//! Okina, Temple to the Grandfathers
//! Legendary Land
//!
//! {T}: Add {G}.
//! {G}, {T}: Target legendary creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 4581214be652: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkinaTempleToTheGrandfathers
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
