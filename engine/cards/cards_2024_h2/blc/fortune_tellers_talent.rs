// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortune Teller's Talent {U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! You may look at the top card of your library any time.
//! {3}{U}: Level 2
//! As long as you've cast a spell this turn, you may play cards from the top of your library.
//! {2}{U}: Level 3
//! Spells you cast from anywhere other than your hand cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_ELSEWHERE: Filter = Filter::AnyOf(&[
    Filter::InZone(Zone::Graveyard),
    Filter::InZone(Zone::Exile),
    Filter::InZone(Zone::Library),
    Filter::InZone(Zone::Command),
    Filter::InZone(Zone::Outside),
]);

/// "As long as you've cast a spell this turn".
const CAST_A_SPELL: Condition = Condition::Compare(
    Amount::SpellsCast(Players::You),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FortuneTellersTalent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::level(2, Cost::mana(mana("{3}{U}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        })
        .only_if(&CAST_A_SPELL)
        .at_class_level(2),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&CAST_A_SPELL)
        .at_class_level(2)
        .in_paragraph_before(),
        Ability::level(3, Cost::mana(mana("{2}{U}"))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            CAST_ELSEWHERE,
            SpellCost::Less(2),
        ))
        .at_class_level(3),
    ])
    .card();
