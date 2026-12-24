// Generated from the card store by `just card header`: notes go below the end marker.
//! Okina, Temple to the Grandfathers
//! Legendary Land
//!
//! {T}: Add {G}.
//! {G}, {T}: Target legendary creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4581214be652, rulings, ui): `just set debt` says what is left to settle.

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
