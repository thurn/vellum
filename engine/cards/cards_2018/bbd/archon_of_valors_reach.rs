// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Valor's Reach {4}{G}{W}
//! Creature — Archon, 5/6
//!
//! Flying, vigilance, trample
//! As this creature enters, choose artifact, enchantment, instant, sorcery, or planeswalker.
//! Players can't cast spells of the chosen type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfValorsReach
    .keywords(
        Keywords::FLYING
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::replacing(&Replacement::choose_card_type_as_enters_among(
            &Filter::Types(
                Types::ARTIFACT
                    .union(Types::ENCHANTMENT)
                    .union(Types::INSTANT)
                    .union(Types::SORCERY)
                    .union(Types::PLANESWALKER),
            ),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Chosen(ChosenKind::CardType)),
            when: When::Never,
        }),
    ])
    .card();
