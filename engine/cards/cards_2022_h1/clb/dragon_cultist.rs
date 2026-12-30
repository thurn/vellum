// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Cultist {4}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "At the beginning of your end step, if a source you controlled
//! dealt 5 or more damage this turn, create a 4/4 red Dragon creature token with flying."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonCultist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::OneSourceDealtAtLeast(5))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
