// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault of the Archangel
//! Land
//!
//! {T}: Add {C}.
//! {2}{W}{B}, {T}: Creatures you control gain deathtouch and lifelink until end of turn.
// End of the generated card header.
// Provisional (unread e84c57da1414, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultOfTheArchangel
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{W}{B}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
