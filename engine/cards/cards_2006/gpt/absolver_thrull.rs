// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolver Thrull {3}{W}
//! Creature — Thrull Cleric, 2/3
//!
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, destroy target enchantment.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::AbsolverThrull
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Absolver Thrull haunts an opponent's creature")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain, Card::AbsolverThrull])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::AbsolverThrull),
                Resolve,
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Graveyard, Card::AbsolverThrull, 0),
                ME.has(Zone::Exile, Card::AbsolverThrull, 1),
            ]),
        // The haunting card goes to its owner's exile once the creature has died, and the
        // ability belongs to that owner.
        Scenario::new("Absolver Thrull triggers from exile when the creature it haunts dies")
            .interaction(&[
                Card::LightningBolt,
                Card::GloriousAnthem,
                Card::IntangibleVirtue,
            ])
            .hand(P0, &[Card::LightningBolt, Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::AbsolverThrull])
            .battlefield(
                P1,
                &[
                    Prop::GreenCreature,
                    Prop::Flier,
                    Card::GloriousAnthem,
                    Card::IntangibleVirtue,
                ],
            )
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::AbsolverThrull),
                Resolve,
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.targets(Card::GloriousAnthem),
                Resolve,
                THEM.has(Zone::Graveyard, Card::GloriousAnthem, 1),
                THEM.has(Zone::Battlefield, Card::IntangibleVirtue, 1),
                ME.has(Zone::Exile, Card::AbsolverThrull, 1),
            ]),
        // Each player owns one of the two cards, and each controls the ability of their own.
        Scenario::new("two players' cards haunt one creature and both trigger when it dies")
            .interaction(&[
                Card::LightningBolt,
                Card::CryOfContrition,
                Card::GloriousAnthem,
            ])
            .hand(
                P0,
                &[
                    Card::CryOfContrition,
                    Card::LightningBolt,
                    Card::LightningBolt,
                ],
            )
            .hand(P1, &[Card::Forest, Card::Island])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::GloriousAnthem,
                ],
            )
            .battlefield(
                P1,
                &[Card::AbsolverThrull, Prop::GreenCreature, Prop::Flier],
            )
            .actions(&[
                ME.casts(Card::CryOfContrition),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Card::Forest),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::AbsolverThrull),
                Resolve,
                THEM.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Exile, Card::CryOfContrition, 1),
                THEM.has(Zone::Exile, Card::AbsolverThrull, 1),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, Card::GloriousAnthem, 1),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Island, 1),
            ]),
    ];
}
