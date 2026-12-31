// Generated from the card store by `just card header`: notes go below the end marker.
//! Consecrate Land {W}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has indestructible and can't be enchanted by other Auras.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsecrateLand
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantBeEnchantedByOthers,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Consecrate Land puts a Psychic Venom already on the land into the graveyard",
    )
    .interaction(&[Card::PsychicVenom])
    .battlefield(P0, &[Card::Forest, Card::Plains])
    .hand(P0, &[Card::ConsecrateLand])
    .battlefield(P1, &[Card::Island, Card::Island])
    .hand(P1, &[Card::PsychicVenom])
    .library(P0, &[Card::Island; 6])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(Card::PsychicVenom),
        THEM.targets(Card::Forest),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(Card::ConsecrateLand),
        ME.targets(Card::Forest),
        Resolve,
        THEM.has(Zone::Graveyard, Card::PsychicVenom, 1),
        ME.controls(Card::ConsecrateLand, 1),
    ])];
}
