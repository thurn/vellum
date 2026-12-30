// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispersteel Dagger {2}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature deals combat damage to a player, you may cast a creature spell from
//! that player's graveyard this turn, and you may spend mana as though it were mana of any color to
//! cast that spell.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static CREATURE_FROM_THEIR_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOnceFromGraveyardOf {
        player: Players::ThatPlayer,
        filter: creature(),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WhispersteelDagger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::ChangeRule {
            rule: &CREATURE_FROM_THEIR_GRAVEYARD,
            duration: Duration::EndOfTurn,
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAGGER: &str = Card::WhispersteelDagger;
    const MURDER: &str = Card::Murder;
    const BEARS: &str = Prop::GreenCreature;

    const ARMS: &[Permanent] = &[Permanent::new(DAGGER), Permanent::new(Prop::Vanilla)];

    /// The Dagger and a creature to carry it, with `lands` to pay with, none of which makes
    /// green.
    const fn armed(name: &'static str, lands: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .permanents(P0, ARMS)
            .battlefield(P0, lands)
            .library(P0, &[Prop::Instant])
            .library(P1, &[Prop::Instant])
    }

    const SIX_SWAMPS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    const EIGHT_SWAMPS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        armed(
            "Whispersteel Dagger lets one creature be cast from their graveyard with black mana",
            EIGHT_SWAMPS,
        )
        .graveyard(P1, &[BEARS, BEARS])
        .actions(&[
            ME.activates(DAGGER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(16),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            // Passing and equipping are all that is left: the other card isn't castable.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
        armed(
            "Whispersteel Dagger reaches a creature card that arrives after it resolved",
            EIGHT_SWAMPS,
        )
        .interaction(&[MURDER])
        .hand(P0, &[MURDER])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            ME.activates(DAGGER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
        armed(
            "Whispersteel Dagger does not let a sorcery card be cast",
            SIX_SWAMPS,
        )
        .graveyard(P1, &[Prop::Sorcery])
        .actions(&[
            ME.activates(DAGGER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
        armed(
            "Whispersteel Dagger's creature keeps to sorcery timing",
            SIX_SWAMPS,
        )
        .interaction(&[MURDER])
        .hand(P0, &[MURDER])
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.activates(DAGGER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            // Passing and Murder: the creature card waits for a main phase.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
        armed(
            "Whispersteel Dagger's permission ends with the turn",
            SIX_SWAMPS,
        )
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.activates(DAGGER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    ];
}
