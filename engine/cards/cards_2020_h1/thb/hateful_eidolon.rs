// Generated from the card store by `just card header`: notes go below the end marker.
//! Hateful Eidolon {B}
//! Enchantment Creature — Spirit, 1/2
//!
//! Lifelink
//! Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached
//! to it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature with an Aura attached to it, whoever controls either.
const ENCHANTED: Filter = Filter::All(&[creature(), Filter::Enchanted { ours: false }]);

/// "Each Aura you controlled that was attached to it."
const YOUR_AURAS: Amount =
    Amount::WereAttached(&Filter::All(&[Filter::Subtype(Subtype::Aura), yours()]));

pub static CARD: CardDef = Printed::HatefulEidolon
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::A(ENCHANTED),
    ))
    .effect(&Effect::Draw {
        player: you(),
        count: YOUR_AURAS,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EIDOLON: &str = Card::HatefulEidolon;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player's Aura makes the creature enchanted, and only yours is counted. Both are in a
        // graveyard before the ability resolves.
        Scenario::new("Hateful Eidolon counts your Auras and not an opponent's")
            .interaction(&[Card::HolyStrength, Card::Pacifism, Card::Murder])
            .battlefield(
                P0,
                &[EIDOLON, Prop::GreenCreature, Card::Plains, Card::Plains],
            )
            .battlefield(
                P1,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::HolyStrength, Card::HolyStrength])
            .hand(P1, &[Card::Pacifism, Card::Murder])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                ME.casts(Card::HolyStrength),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::HolyStrength),
                ME.targets(Prop::GreenCreature),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Pacifism),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                THEM.casts(Card::Murder),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Graveyard, Card::HolyStrength, 2),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
        // Its ruling: it triggers for each enchanted creature that dies with it, itself included.
        Scenario::new("Hateful Eidolon triggers for itself and each creature that dies with it")
            .interaction(&[Card::HolyStrength, Card::WrathOfGod])
            .battlefield(
                P0,
                &[
                    EIDOLON,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .hand(
                P0,
                &[Card::HolyStrength, Card::HolyStrength, Card::WrathOfGod],
            )
            .library(P0, &[Card::Island; 10])
            .actions(&[
                ME.casts(Card::HolyStrength),
                ME.targets(EIDOLON),
                Resolve,
                ME.casts(Card::HolyStrength),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::WrathOfGod),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, EIDOLON),
                stack(2),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
