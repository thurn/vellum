// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanar, Unfinished Genius {U}{R}
//! Legendary Creature — Goblin Sorcerer, 0/4
//!
//! Sanar enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! {T}: Create a Treasure token. Activate only if you've cast an instant or sorcery spell this
//! turn.
//!
//! Wild Idea {3}{U}{R}
//! Sorcery
//!
//! Search your library for an instant or sorcery card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = card_with_shape(
    Card::SanarUnfinishedGeniusWildIdea,
    PrintedShape::SanarUnfinishedGenius,
    &[
        Printed::SanarUnfinishedGenius.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::activated(Cost::TAP)
                .only_if(&Condition::CastSpellThisTurn(
                    Players::You,
                    &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ))
                .effect(&create_tokens(you(), &TREASURE, 1)),
        ]),
        Printed::WildIdea.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            Found::RevealToHand,
        ))]),
    ],
)
.creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sanar makes a Treasure only after an instant")
                .interaction(&[Card::Shock])
                .battlefield(P0, &[Card::SanarUnfinishedGeniusWildIdea, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .actions(&[
                    ME.can_activate("Sanar, Unfinished Genius", false),
                    ME.casts(Card::Shock),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.activates("Sanar, Unfinished Genius", 1),
                    Resolve,
                    ME.controls("Treasure Token", 1),
                ]),
        ];
}
