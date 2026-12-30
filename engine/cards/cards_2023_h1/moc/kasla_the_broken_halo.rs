// Generated from the card store by `just card header`: notes go below the end marker.
//! Kasla, the Broken Halo {3}{U}{R}{W}
//! Legendary Creature — Angel Ally, 5/4
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying, vigilance, haste
//! Whenever you cast another spell that has convoke, scry 2, then draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::KaslaTheBrokenHalo
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::triggered(
        &Trigger::of(
            vellum_card::TriggerEvent::Casts,
            Subject::Another(Filter::Keywords(Keywords::CONVOKE)),
        )
        .whose(Players::You),
    )
    .effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KASLA: &str = Card::KaslaTheBrokenHalo;
    const BOLT: &str = Card::LightningBolt;
    const STOKE: &str = Card::StokeTheFlames;

    const WAND: &str = Card::WandOfTheWorldsoul;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Kasla draws for a convoke spell no creature helped cast, and not for another",
        )
        .interaction(&[BOLT, STOKE])
        .permanents(P0, &[Permanent::new(KASLA).tapped()])
        .battlefield(P0, &[Card::Mountain; 5])
        .hand(P0, &[BOLT, STOKE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.casts(STOKE),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.done_picking(),
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            THEM.life(13),
        ]),
        Scenario::new("Kasla draws for the spell the Wand gives convoke")
            .interaction(&[WAND])
            .permanents(P0, &[Permanent::new(KASLA).tapped()])
            .battlefield(
                P0,
                &[WAND, Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .hand(P0, &[BEAR, BEAR])
            .actions(&[
                ME.activates(WAND, 2),
                Resolve,
                ME.casts(BEAR),
                stack(2),
                Resolve,
                ME.done_picking(),
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                ME.casts(BEAR),
                stack(1),
                Resolve,
                ME.controls(BEAR, 2),
            ]),
    ];
}
