// Generated from the card store by `just card header`: notes go below the end marker.
//! Peerless Samurai {2}{R}
//! Creature — Human Samurai, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever a Samurai or Warrior you control attacks alone, the next spell you cast this turn costs
//! {1} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a Samurai or Warrior you control attacks alone".
const ATTACKS_ALONE: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef =
    Printed::PeerlessSamurai
        .keywords(Keywords::MENACE)
        .abilities(
            &[Ability::triggered(&ATTACKS_ALONE).effect(&Effect::Keyword(
                &KeywordEffect::NextSpell(NextSpellEffect::NextSpellCostsLess(you(), 1)),
            ))],
        )
        .card();
