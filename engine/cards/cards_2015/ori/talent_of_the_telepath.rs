// Generated from the card store by `just card header`: notes go below the end marker.
//! Talent of the Telepath {2}{U}{U}
//! Sorcery
//!
//! Target opponent reveals the top seven cards of their library. You may cast an instant or sorcery
//! spell from among them without paying its mana cost. Then that player puts the rest into their
//! graveyard.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may
//! cast up to two instant and/or sorcery spells from among the revealed cards instead of one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

const REVEALED_SPELLS: Objects = Objects::Matching(&Objects::LookedAt, INSTANT_OR_SORCERY);

pub static CARD: CardDef = Printed::TalentOfTheTelepath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Reveal(Objects::LibraryTop {
                players: &target_player(),
                count: &Amount::Fixed(7),
            }),
            if_else(
                spell_mastery(),
                &may_cast_up_to_on(you(), Objects::LookedAt, &TERMS, 2),
                &may_cast_up_to_on(you(), Objects::LookedAt, &TERMS, 1),
            ),
            put_into_graveyard(Objects::LookedAt),
        ]))])
    .flavor_words(&[FlavorWord::instead_if(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
