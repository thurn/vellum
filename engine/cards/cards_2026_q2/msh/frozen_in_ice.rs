// Generated from the card store by `just card header`: notes go below the end marker.
//! Frozen in Ice {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature loses all abilities and can't become untapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrozenInIce
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantUntap(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FROZEN: &str = Card::FrozenInIce;
    const HELD: &str = Prop::GreenCreature;
    const OTHER: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A limit of one untap leaves the creature Frozen in Ice holds out of the choice",
    )
    .interaction(&[Card::StoicAngel])
    .battlefield(
        P0,
        &[Card::Island, Card::Island, Card::Island, Card::StoicAngel],
    )
    .hand(P0, &[FROZEN])
    .permanents(
        P1,
        &[
            Permanent::new(HELD).tapped(),
            Permanent::new(OTHER).tapped(),
        ],
    )
    .actions(&[
        ME.casts(FROZEN),
        ME.targets(HELD),
        Resolve,
        Resolve,
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(HELD, 1),
        THEM.tapped(OTHER, 0),
    ])];
}
