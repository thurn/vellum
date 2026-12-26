// Generated from the card store by `just card header`: notes go below the end marker.
//! Norika Yamazaki, the Poet {2}{W}
//! Legendary Creature — Human Samurai, 3/2
//!
//! Vigilance
//! Whenever a Samurai or Warrior you control attacks alone, you may cast target enchantment card
//! from your graveyard this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SAMURAI_OR_WARRIOR_ALONE: Trigger = Trigger::attacks_alone(
    Subject::A(Filter::AnyOf(&[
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

pub static CARD: CardDef = Printed::NorikaYamazakiThePoet
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&SAMURAI_OR_WARRIOR_ALONE)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&permit_cast(
            you(),
            target(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.worded_this_turn(),
        ))])
    .card();
