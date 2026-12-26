// Generated from the card store by `just card header`: notes go below the end marker.
//! Feywild Visitor {2}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever one or more nontoken creatures you control deal
//! combat damage to a player, you create a 1/1 blue Faerie Dragon creature token with flying."
// End of the generated card header.
// Provisional (unread c87d14becc18, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Feywild Visitor
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);
static FAERIE_DRAGON: CardDef = Token::FaerieDragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FeywildVisitor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).says_you(), Wording::of_grant(0).says_you()])
    .grants(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FAERIE_DRAGON, 1))])
    .card()
    .creating(&[&FAERIE_DRAGON]);
