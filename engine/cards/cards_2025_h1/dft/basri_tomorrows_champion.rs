// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri, Tomorrow's Champion {W}
//! Legendary Creature — Human Knight, 2/1
//!
//! {W}, {T}, Exert Basri: Create a 1/1 white Cat creature token with lifelink. (An exerted creature
//! won't untap during your next untap step.)
//! Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
//! When you cycle this card, Cats you control gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::BasriTomorrowsChampion
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::EXERT]))
            .effect(&create_tokens(you(), &CAT, 1)),
        Ability::cycling(mana("{2}{W}")),
        Ability::when_cycled(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cat),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
