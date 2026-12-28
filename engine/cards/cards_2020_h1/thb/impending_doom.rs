// Generated from the card store by `just card header`: notes go below the end marker.
//! Impending Doom {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and attacks each combat if able.
//! When enchanted creature dies, this Aura deals 3 damage to that creature's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpendingDoom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&deal_damage_to(controller_of(that_card()), 3)),
    ])
    .wordings(&[Wording::of(3).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOOM: &str = Card::ImpendingDoom;
    const SOLDIER: &str = "Soldier Token";
    const LANDS: [&str; 11] = [
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // P1 owns the creature, but P0 controlled it as it died.
        Scenario::new("Impending Doom damages the last controller of a dead stolen creature")
            .interaction(&[Card::ControlMagic, Card::Murder])
            .hand(P0, &[Card::ControlMagic, DOOM, Card::Murder])
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(DOOM),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 4),
                ME.casts(Card::Murder),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.life(17),
                THEM.life(20),
            ]),
        // The creature's controller, not the Aura's.
        Scenario::new("Impending Doom damages the opponent whose enchanted creature dies")
            .interaction(&[Card::Murder])
            .hand(P0, &[DOOM, Card::Murder])
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(DOOM),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                Resolve,
                THEM.life(17),
                ME.life(20),
            ]),
        // A token leaves no card behind to read.
        Scenario::new("Impending Doom damages the last controller of a dead stolen token")
            .interaction(&[Card::ControlMagic, Card::Murder, Card::RaiseTheAlarm])
            .hand(P0, &[Card::ControlMagic, DOOM, Card::Murder])
            .battlefield(P0, &LANDS)
            .permanents(P1, &[Permanent::token(SOLDIER)])
            .hand(P1, &[Card::RaiseTheAlarm])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(DOOM),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                Resolve,
                ME.life(17),
                THEM.life(20),
            ]),
        // The dead card is exiled while the ability waits on the stack.
        Scenario::new("Impending Doom still damages once the dead card has left the graveyard")
            .interaction(&[Card::ControlMagic, Card::Murder, Card::Cremate])
            .hand(P0, &[Card::ControlMagic, DOOM, Card::Murder])
            .battlefield(P0, &LANDS)
            .hand(P1, &[Card::Cremate])
            .battlefield(P1, &[Card::Swamp, Prop::Vanilla])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(DOOM),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Cremate),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ME.life(17),
                THEM.life(20),
            ]),
    ];
}
