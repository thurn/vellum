// Generated from the card store by `just card header`: notes go below the end marker.
//! Detective's Satchel {2}{U}{R}
//! Artifact
//!
//! When this artifact enters, investigate twice. (To investigate, create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! {T}: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only if you've
//! sacrificed an artifact this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

static THOPTER: CardDef = Token::ThopterTokenC11.keywords(Keywords::FLYING).card();

static SACRIFICED_AN_ARTIFACT: Condition =
    Condition::SacrificedThisTurn(Players::You, &Filter::Types(Types::ARTIFACT));

pub static CARD: CardDef = Printed::DetectivesSatchel
    .abilities(&[
        when_enters(&Effect::Keyword(&INVESTIGATE_TWICE)),
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP]))
            .only_if(&SACRIFICED_AN_ARTIFACT)
            .effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&CLUE, &THOPTER]);
