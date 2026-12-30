// Generated from the card store by `just card header`: notes go below the end marker.
//! Eleven, the Mage {1}{U}{B}{R}
//! Legendary Creature — Human Wizard, 3/5
//!
//! Your maximum hand size is eleven.
//! Whenever Eleven, the Mage attacks, you draw a card and you lose 1 life. Then if you have eleven
//! or more cards in your hand, you may cast an instant or sorcery spell from your hand without
//! paying its mana cost.
//! Friends forever (You can have two commanders if both have friends forever.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter =
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);

pub static CARD: CardDef = Printed::ElevenTheMage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(11)),
            when: When::AsUsual,
        }),
        whenever_attacks(&sequence(&[
            draw(you(), 1),
            lose_life(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(11),
                ),
                &may_cast_on(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    &CastTerms::FREE.spells(&INSTANT_OR_SORCERY),
                ),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::FriendsForever),
    ])
    .card();
