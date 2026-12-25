// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanweir Battlements
//! Land
//!
//! {T}: Add {C}.
//! {R}, {T}: Target creature gains haste until end of turn.
//! {3}{R}{R}, {T}: If you both own and control this land and a creature named Hanweir Garrison,
//! exile them, then meld them into Hanweir, the Writhing Township.
// End of the generated card header.
// Provisional (unread ae57631d44f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HanweirBattlements,
    PrintedShape::HanweirBattlements,
    &[Printed::HanweirBattlements.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{3}{R}{R}"), &[CostPart::TAP])).effect(&if_then(
            own_and_control_meld_pair(Filter::Types(Types::CREATURE)),
            &meld(Filter::Types(Types::CREATURE)),
        )),
    ])],
);
