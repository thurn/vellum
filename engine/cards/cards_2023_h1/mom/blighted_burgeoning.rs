// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Burgeoning {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and
//! "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedBurgeoning
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(1))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
