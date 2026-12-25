// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnus the Red {3}{U}{R}
//! Legendary Creature — Demon Primarch, 4/5
//!
//! Flying
//! Unearthly Power — Instant and sorcery spells you cast cost {1} less to cast for each creature
//! token you control.
//! Blade of Magnus — Whenever Magnus the Red deals combat damage to a player, create a 3/3 red
//! Spawn creature token.
// End of the generated card header.
// Provisional (unread 532b380ec12f, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Magnus the Red
static SPAWN: CardDef = Token::SpawnToken.card();

pub static CARD: CardDef = Printed::MagnusTheRed
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])))),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &SPAWN,
            1,
        )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Unearthly Power"),
        FlavorWord::new(1, "Blade of Magnus"),
    ])
    .card()
    .creating(&[&SPAWN]);
