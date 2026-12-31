// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Mage of Zhalfir {2}{U}{U}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Flash
//! Creature cards you own that aren't on the battlefield have flash.
//! Each opponent can cast spells only any time they could cast a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferiMageOfZhalfir
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::InZone(Zone::Battlefield)),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLASH)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::OnlyAsSorcery,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Teferi lets a commander creature be cast from the command zone in combat",
    )
    .interaction(&[Card::DaxosOfMeletis])
    .at(1, P0, TurnStep::BeginningOfCombat)
    .format(GameFormat::Commander)
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Plains,
            Card::Island,
            Card::TeferiMageOfZhalfir,
        ],
    )
    .command_zone(P0, &[Card::DaxosOfMeletis])
    .command_zone(P1, &[Prop::Vanilla])
    .actions(&[
        Action::cast(P0, Card::DaxosOfMeletis),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::DaxosOfMeletis,
            count: 1,
        }),
    ])];
}
