// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of the Magistrate
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Target creature gains protection from artifacts until end of turn.
// End of the generated card header.
// Provisional (unread 4cd3a2e496a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfTheMagistrate
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::From(
                    &Filter::Types(Types::ARTIFACT),
                ))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
