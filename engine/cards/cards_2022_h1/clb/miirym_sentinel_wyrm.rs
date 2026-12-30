// Generated from the card store by `just card header`: notes go below the end marker.
//! Miirym, Sentinel Wyrm {3}{G}{U}{R}
//! Legendary Creature — Dragon Spirit, 6/6
//!
//! Flying, ward {2}
//! Whenever another nontoken Dragon you control enters, create a token that's a copy of it, except
//! the token isn't legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever another nontoken Dragon you control enters".
const DRAGON_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MiirymSentinelWyrm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&DRAGON_ENTERS).effect(&create_copy_except(
            you(),
            Objects::TriggeredOn,
            ExceptIx::new(0),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Token)),
    ])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
