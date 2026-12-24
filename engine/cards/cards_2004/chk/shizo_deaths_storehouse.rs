// Generated from the card store by `just card header`: notes go below the end marker.
//! Shizo, Death's Storehouse
//! Legendary Land
//!
//! {T}: Add {B}.
//! {B}, {T}: Target legendary creature gains fear until end of turn. (It can't be blocked except by
//! artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread c117ce6d660c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShizoDeathsStorehouse
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FEAR)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
