// Generated from the card store by `just card header`: notes go below the end marker.
//! Ipnu Rivulet
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add {U}.
//! {1}{U}, {T}, Sacrifice a Desert: Target player mills four cards. (They put the top four cards of
//! their library into their graveyard.)
// End of the generated card header.
// Phase draft 0d1dc1621632: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IpnuRivulet
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Blue),
        ),
        Ability::activated(Cost::of(
            mana("{1}{U}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Desert)),
            ],
        ))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4)),
    ])
    .card();
