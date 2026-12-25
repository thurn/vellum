// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliod, the Radiant Dawn {2}{W}{W}
//! Legendary Enchantment Creature — God, 4/4
//!
//! When Heliod enters, return target enchantment card that isn't a God from your graveyard to your
//! hand.
//! {3}{U/P}: Transform Heliod. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2
//! life.)
//!
//! Heliod, the Warped Eclipse
//! Legendary Enchantment Creature — Phyrexian God, 4/6
//!
//! You may cast spells as though they had flash.
//! Spells you cast cost {1} less to cast for each card your opponents have drawn this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENT_DRAWS: Amount =
    Amount::Tally(Players::EachOpponent, Tally::CardsDrawn, Span::ThisTurn);

pub static CARD: CardDef = card_with_shape(
    Card::HeliodTheRadiantDawn,
    PrintedShape::HeliodTheRadiantDawn,
    &[
        Printed::HeliodTheRadiantDawn.abilities(&[
            when_enters(&return_to_hand(target())).target(&TargetSpec::graveyard_card(
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::God)),
                    Filter::Owned(&Players::You),
                ]),
            )),
            Ability::activated(Cost::mana(mana("{U/P}{3}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::HeliodTheWarpedEclipse.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CastSpells(Filter::Any),
                when: When::AsInstant,
            }),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::LessBy(&OPPONENT_DRAWS),
            )),
        ]),
    ],
);
