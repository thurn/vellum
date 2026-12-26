// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Synthesizer {R}
//! Artifact
//!
//! When this artifact enters or leaves the battlefield, exile the top card of your library. Until
//! end of turn, you may play that card.
//! {2}{R}, Sacrifice this artifact: Create a 2/2 white Samurai creature token with vigilance.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread fb12c5093492, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Experimental Synthesizer
static JOINED_EFFECT_0: Effect = sequence(&[
    exile(top_of_library(&you(), 1)),
    permit_cast(
        you(),
        those(),
        Duration::EndOfTurn,
        CastTerms::PLAIN.played(),
    ),
]);
static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::ExperimentalSynthesizer
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&create_tokens(you(), &SAMURAI, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card()
    .creating(&[&SAMURAI]);
