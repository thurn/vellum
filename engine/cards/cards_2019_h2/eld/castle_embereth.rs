// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Embereth
//! Land
//!
//! This land enters tapped unless you control a Mountain.
//! {T}: Add {R}.
//! {1}{R}{R}, {T}: Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a26ef099a703, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleEmbereth
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Mountain),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
