// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscape Master {2}{W}{W}
//! Creature — Human Wizard, 2/2
//!
//! {G}{G}, {T}: Creatures you control get +2/+2 until end of turn.
//! {U}{U}, {T}: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread d0d1ed78771a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscapeMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
