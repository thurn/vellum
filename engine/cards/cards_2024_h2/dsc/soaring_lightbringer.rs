// Generated from the card store by `just card header`: notes go below the end marker.
//! Soaring Lightbringer {4}{W}
//! Enchantment Creature — Bird Glimmer, 4/5
//!
//! Flying
//! Other enchantment creatures you control have flying.
//! Whenever you attack a player, create a 1/1 white Glimmer enchantment creature token that's
//! tapped and attacking that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GLIMMER: CardDef = Token::GlimmerToken.card();

pub static CARD: CardDef = Printed::SoaringLightbringer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player())
            },
        )
        .effect(&create_tokens_arriving(
            you(),
            &GLIMMER,
            Amount::Fixed(1),
            Arrival::attacking_that_player(),
        )),
    ])
    .card()
    .creating(&[&GLIMMER]);
