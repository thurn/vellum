// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezrim, Agency Chief {1}{W}{W}{U}{U}
//! Legendary Creature — Archon Detective, 5/5
//!
//! Flying
//! When Ezrim enters, investigate twice. (To investigate, create a Clue token. It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
//! {1}, Sacrifice an artifact: Ezrim gains your choice of vigilance, lifelink, or hexproof until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

static CHOICE: [Modification; 3] = [
    Modification::AddKeywords(Keywords::VIGILANCE),
    Modification::AddKeywords(Keywords::LIFELINK),
    Modification::AddKeywords(Keywords::HEXPROOF),
];

pub static CARD: CardDef = Printed::EzrimAgencyChief
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::Keyword(&INVESTIGATE_TWICE)),
        Ability::activated(Cost::of(
            ManaCost::generic(1),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&modify_by_choice(this(), &CHOICE, Duration::EndOfTurn)),
    ])
    .card()
    .creating(&[&CLUE]);
