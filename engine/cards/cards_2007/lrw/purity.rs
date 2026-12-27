// Generated from the card store by `just card header`: notes go below the end marker.
//! Purity {3}{W}{W}{W}
//! Creature — Elemental Incarnation, 6/6
//!
//! Flying
//! If noncombat damage would be dealt to you, prevent that damage. You gain life equal to the
//! damage prevented this way.
//! When Purity is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::DamageMatch;

/// "Noncombat damage would be dealt to you."
static NONCOMBAT_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: Some(false),
};

pub static CARD: CardDef = Printed::Purity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_to_gain_life(
            &NONCOMBAT_TO_YOU,
        )),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(owner_of(Objects::This), Objects::This)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PURITY: &str = Card::Purity;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A burn spell gives Purity's controller life instead of damage")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[PURITY])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(23),
            ]),
        Scenario::new("Combat damage to Purity's controller is dealt")
            .interaction(&[])
            .permanents(P1, &[Permanent::new(PURITY).tapped()])
            .battlefield(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(18),
            ]),
        // Purity watches its controller only: neither the other player nor Purity itself.
        Scenario::new("Damage to the other player is dealt beside Purity's")
            .interaction(&[Card::FlameRift])
            .battlefield(P0, &[PURITY, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::FlameRift])
            .actions(&[
                ME.casts(Card::FlameRift),
                Resolve,
                ME.life(24),
                THEM.life(16),
            ]),
        // The first of two leaves the other no damage to prevent.
        Scenario::new("Two Puritys gain the life once")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[PURITY, PURITY])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(23),
            ]),
        // None of it was prevented this way, so no life would be gained even without Leyline of
        // Punishment's other ability.
        Scenario::new(
            "Damage that can't be prevented is dealt and gains Purity's controller nothing",
        )
        .interaction(&[Card::LightningBolt, Card::LeylineOfPunishment])
        .battlefield(P1, &[PURITY])
        .hand(P0, &[Card::LightningBolt])
        .battlefield(P0, &[Card::Mountain, Card::LeylineOfPunishment])
        .actions(&[
            ME.casts(Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
        Scenario::new("Purity destroyed is shuffled into its owner's library")
            .interaction(&[Card::GetLost])
            .battlefield(P1, &[PURITY])
            .hand(P0, &[Card::GetLost])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::GetLost),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, PURITY, 0),
                THEM.has(Zone::Library, PURITY, 1),
            ]),
    ];
}
