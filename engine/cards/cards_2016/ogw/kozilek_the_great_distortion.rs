// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek, the Great Distortion {8}{C}{C}
//! Legendary Creature — Eldrazi, 12/12
//!
//! When you cast this spell, if you have fewer than seven cards in hand, draw cards equal to the
//! difference.
//! Menace
//! Discard a card with mana value X: Counter target spell with mana value X.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in your hand.
const HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::KozilekTheGreatDistortion
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .only_if(&Condition::Compare(
                HAND,
                Comparison::LessThan,
                Amount::Fixed(7),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Difference(&Amount::Fixed(7), &HAND),
            }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(mana_value_is_x())]))
            .x_from_cost()
            .target(&TargetSpec::one(TargetKind::Spell, mana_value_is_x()))
            .effect(&counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KOZILEK: &str = Card::KozilekTheGreatDistortion;
    const BOLT: &str = Card::LightningBolt;

    /// Player 1 holds a Lightning Bolt they can pay for, and player 0 has Kozilek.
    const fn bolted(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[KOZILEK])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
    }

    /// The library, so that the cards drawn are Grizzly Bears.
    const BEARS: &[&str] = &[Card::GrizzlyBears; 10];

    /// Ten Wastes for Kozilek and four Islands for Inspiration.
    const LANDS: &[&str] = &{
        let mut lands = [Card::Wastes; 14];
        let mut i = 10;
        while i < lands.len() {
            lands[i] = Card::Island;
            i += 1;
        }
        lands
    };

    /// Kozilek, Inspiration and five cards that stay.
    const FULL_HAND: &[&str] = &[
        KOZILEK,
        Card::Inspiration,
        Card::HillGiant,
        Card::HillGiant,
        Card::HillGiant,
        Card::HillGiant,
        Card::HillGiant,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        bolted("Kozilek counters a spell by discarding a card with its mana value")
            .hand(P0, &[Card::Blaze, Card::Shock, Card::HillGiant])
            .interaction(&[BOLT, Card::Blaze, Card::Shock])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                // Blaze in hand has X 0, so its mana value is 1.
                ME.activates(KOZILEK, 1),
                ME.chooses(DecisionKind::ChooseObject, Card::Blaze),
                Resolve,
                ME.has(Zone::Graveyard, Card::Blaze, 1),
                ME.has(Zone::Hand, Card::HillGiant, 1),
                THEM.has(Zone::Graveyard, BOLT, 1),
                ME.life(20),
            ]),
        bolted("Kozilek's ability is not offered without a card of the spell's mana value")
            .hand(P0, &[Card::HillGiant, Card::Counterspell])
            .battlefield(P0, &[KOZILEK, Card::Island, Card::Island])
            .interaction(&[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.can_activate(KOZILEK, false),
                Resolve,
                ME.life(17),
            ]),
        Scenario::new("A spell's announced X counts in the mana value Kozilek matches")
            .battlefield(P0, &[KOZILEK])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P0, &[Card::HillGiant])
            .hand(P1, &[Card::BlueSunsZenith])
            .interaction(&[Card::BlueSunsZenith])
            .actions(&[
                THEM.casts(Card::BlueSunsZenith),
                THEM.answers(DecisionKind::X, Pick::Number { n: 1 }),
                THEM.targets_player(THEM),
                ME.activates(KOZILEK, 1),
                Resolve,
                ME.has(Zone::Graveyard, Card::HillGiant, 1),
                THEM.has(Zone::Graveyard, Card::BlueSunsZenith, 1),
                THEM.has(Zone::Hand, Card::BlueSunsZenith, 0),
            ]),
        Scenario::new("Kozilek counters a spell of mana value 0 by discarding a land")
            .battlefield(P0, &[KOZILEK])
            .hand(P0, &[Card::Mountain, Card::Plains])
            .hand(P1, &[Card::Ornithopter])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::Ornithopter),
                ME.activates(KOZILEK, 1),
                ME.chooses(DecisionKind::ChooseObject, Card::Mountain),
                Resolve,
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
            ]),
        Scenario::new("A card discarded to counter an uncounterable spell stays discarded")
            .battlefield(P0, &[KOZILEK, Card::MerfolkOfThePearlTrident])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .hand(P1, &[Card::RendingVolley])
            .interaction(&[BOLT, Card::RendingVolley])
            .actions(&[
                THEM.casts(Card::RendingVolley),
                ME.activates(KOZILEK, 1),
                Resolve,
                ME.has(Zone::Graveyard, Card::LightningBolt, 1),
                Resolve,
                ME.has(Zone::Graveyard, Card::MerfolkOfThePearlTrident, 1),
            ]),
        bolted("A card discarded for a target that is gone stays discarded")
            .hand(P0, &[BOLT, Card::Counterspell])
            .battlefield(P0, &[KOZILEK, Card::Island, Card::Island])
            .interaction(&[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.activates(KOZILEK, 1),
                ME.casts(Card::Counterspell),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, BOLT, 1),
                THEM.has(Zone::Graveyard, BOLT, 1),
                ME.life(20),
            ]),
        Scenario::new("Casting Kozilek draws up to seven cards")
            .battlefield(P0, &[Card::Wastes; 10])
            .hand(P0, &[KOZILEK, Card::Mountain])
            .library(P0, BEARS)
            .actions(&[
                ME.casts(KOZILEK),
                Resolve,
                ME.has(Zone::Hand, Card::GrizzlyBears, 6),
                Resolve,
                ME.controls(KOZILEK, 1),
            ]),
        Scenario::new("Kozilek's trigger draws nothing with seven cards in hand by then")
            .battlefield(P0, LANDS)
            .hand(P0, FULL_HAND)
            .library(P0, BEARS)
            .interaction(&[Card::Inspiration])
            .actions(&[
                ME.casts(KOZILEK),
                ME.casts(Card::Inspiration),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Hand, Card::GrizzlyBears, 2),
                Resolve,
                ME.has(Zone::Hand, Card::GrizzlyBears, 2),
                ME.has(Zone::Hand, Card::HillGiant, 5),
            ]),
    ];
}
