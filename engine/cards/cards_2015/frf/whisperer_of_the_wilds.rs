// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisperer of the Wilds {1}{G}
//! Creature — Human Shaman, 0/2
//!
//! {T}: Add {G}.
//! Ferocious — {T}: Add {G}{G}. Activate only if you control a creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread eafb502ff66f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispererOfTheWilds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Ferocious")])
    .card();
