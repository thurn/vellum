// Generated from the card store by `just card header`: notes go below the end marker.
//! Ba Sing Se
//! Land
//!
//! This land enters tapped unless you control a basic land.
//! {T}: Add {G}.
//! {2}{G}, {T}: Earthbend 2. Activate only as a sorcery. (Target land you control becomes a 0/0
//! creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is
//! exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaSingSe
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(2))),
    ])
    .card();
