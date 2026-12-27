// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigor {3}{G}{G}{G}
//! Creature — Elemental Incarnation, 6/6
//!
//! Trample
//! If damage would be dealt to another creature you control, prevent that damage. Put a +1/+1
//! counter on that creature for each 1 damage prevented this way.
//! When Vigor is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::DamageMatch;

/// "Damage would be dealt to another creature you control."
static TO_ANOTHER_CREATURE: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::Other(&Objects::All {
        zone: Zone::Battlefield,
        filter: creature_you_control(),
    }))),
    combat: None,
};

pub static CARD: CardDef = Printed::Vigor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_for_counters_on_damaged(
            &TO_ANOTHER_CREATURE,
            CounterKind::PlusOne,
        )),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(owner_of(Objects::This), Objects::This)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VIGOR: &str = Card::Vigor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A burned creature gets a counter for each damage and Vigor gets none")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[VIGOR, Prop::Vanilla])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
                THEM.counters(VIGOR, CounterKind::PlusOne, 0),
            ]),
        // The ability says "another creature", so Vigor is dealt the damage and dies.
        Scenario::new("Damage to Vigor itself is dealt")
            .interaction(&[Card::SearingWind])
            .battlefield(P1, &[VIGOR])
            .hand(P0, &[Card::SearingWind])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::SearingWind),
                ME.targets(VIGOR),
                Resolve,
                Resolve,
                THEM.controls(VIGOR, 0),
                THEM.has(Zone::Library, VIGOR, 1),
            ]),
        Scenario::new("Combat damage to a blocker becomes counters on it")
            .interaction(&[Card::CrawWurm])
            .permanents(
                P1,
                &[
                    Permanent::new(VIGOR).tapped(),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .battlefield(P0, &[Card::CrawWurm])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::CrawWurm),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 6),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // The other player's creature dies, and each of Vigor's controller's gets its own
        // counters.
        Scenario::new("Pyroclasm puts counters on each creature of Vigor's controller but Vigor")
            .interaction(&[Card::Pyroclasm])
            .battlefield(
                P0,
                &[
                    VIGOR,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Pyroclasm])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::Pyroclasm),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 2),
                ME.counters(VIGOR, CounterKind::PlusOne, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("Damage that can't be prevented is dealt and puts no counters")
            .interaction(&[Card::LightningBolt, Card::LeylineOfPunishment])
            .battlefield(P1, &[VIGOR, Card::CrawWurm])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain, Card::LeylineOfPunishment])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::CrawWurm),
                Resolve,
                THEM.counters(Card::CrawWurm, CounterKind::PlusOne, 0),
            ]),
    ];
}
