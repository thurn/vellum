// Generated from the card store by `just card header`: notes go below the end marker.
//! Animist's Awakening {X}{G}
//! Sorcery
//!
//! Reveal the top X cards of your library. Put all land cards from among them onto the battlefield
//! tapped and the rest on the bottom of your library in a random order.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, untap
//! those lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Choose = Choose {
    count: u8::MAX,
    up_to: false,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::AnimistsAwakening
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::X,
            take: Taken::ChooseRevealed(&LANDS),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        },
        if_then(spell_mastery(), &Effect::Untap(those())),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
