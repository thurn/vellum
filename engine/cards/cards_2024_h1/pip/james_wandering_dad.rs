// Generated from the card store by `just card header`: notes go below the end marker.
//! James, Wandering Dad {2}{U}
//! Legendary Creature — Human Scientist, 2/4
//!
//! {T}: Add {C}{C}. Spend this mana only to activate abilities.
//!
//! Follow Him {X}{U}{U}
//! Instant — Adventure
//!
//! Investigate X times. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 25416bf4ab04, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = card_with_shape(
    Card::JamesWanderingDad,
    PrintedShape::JamesWanderingDad,
    &[
        Printed::JamesWanderingDad.abilities(&[Ability::tap_for_mana(ManaSet::of(
            ManaColor::Colorless,
            2,
        ))
        .spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[]),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        })]),
        Printed::FollowHim
            .abilities(&[Ability::spell().effect(&do_times(&Amount::X, &investigate()))]),
    ],
)
.creating(&[&crate::tokens::CLUE]);
