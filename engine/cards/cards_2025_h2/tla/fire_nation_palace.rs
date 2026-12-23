// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Palace
//! Land
//!
//! This land enters tapped unless you control a basic land.
//! {T}: Add {R}.
//! {1}{R}, {T}: Target creature you control gains firebending 4 until end of turn. (Whenever it
//! attacks, add {R}{R}{R}{R}. This mana lasts until end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireNationPalace
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[firebending(4)])
    .card();
