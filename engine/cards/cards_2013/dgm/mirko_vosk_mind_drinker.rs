// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirko Vosk, Mind Drinker {3}{U}{B}
//! Legendary Creature — Vampire, 2/4
//!
//! Flying
//! Whenever Mirko Vosk deals combat damage to a player, that player reveals cards from the top of
//! their library until they reveal four land cards, then puts those cards into their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirkoVoskMindDrinker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&reveal_until_then(
            that_player(),
            Filter::Types(Types::LAND),
            &Revealed {
                found: PutTo::Graveyard,
                rest: LibraryRest::Graveyard,
                matches: 4,
            },
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
