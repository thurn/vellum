//! A land card put onto the battlefield from among the cards that cascade exiled
//! ([`vellum_card::Governed::LandDuringCascade`]), as Averna, the Chaos Bloom lets its controller do.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

pub(super) const AVERNA: &str = names::AVERNA_THE_CHAOS_BLOOM;
/// {1}{G}{U}, with cascade.
const AGENT: &str = names::SHARDLESS_AGENT;
/// {2}{R}{G}, with cascade.
const ELF: &str = names::BLOODBRAID_ELF;
/// {1}{G}, which either cascade finds.
const MUSCLE: &str = names::MUSCLE_SLIVER;
/// "The 'legend rule' doesn't apply."
const GALLERY: &str = names::MIRROR_GALLERY;
/// "Landfall — Whenever a land you control enters, exile cards from the top of your library until
/// you exile a nonland card. You may cast that card this turn."
const BRUNTAR: &str = names::TERRITORIAL_BRUNTAR;
const UNSUMMON: &str = names::UNSUMMON;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Averna and the mana for Shardless Agent, which is in hand.
const fn with_averna(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[AGENT, MUSCLE])
        .battlefield(P0, &[AVERNA, FOREST, ISLAND, ISLAND])
        .hand(P0, &[AGENT])
}

pub(super) const SCENARIOS: &[Scenario] = &[
    with_averna("A land exiled by cascade enters tapped before the nonland card is cast")
        .library(P0, &[PLAINS, SWAMP, MUSCLE, MOUNTAIN])
        .actions(&[
            ME.casts(AGENT),
            stack(2),
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            stack(2),
            ME.tapped(SWAMP, 1),
            ME.controls(PLAINS, 0),
            // Plains goes to the bottom of the library, under Mountain.
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 2),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    with_averna("The player who cascades may leave every land in exile")
        .library(P0, &[PLAINS, MUSCLE, MOUNTAIN])
        .actions(&[
            ME.casts(AGENT),
            Resolve,
            ME.done_picking(),
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            ME.controls(PLAINS, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    // "If you don't cast the nonland card you reveal, or if you don't reveal any nonland cards with
    // lesser mana value, you can still put a land card onto the battlefield".
    with_averna("A land enters even if cascade finds no nonland card")
        .interaction(&[AGENT])
        .library(P0, &[PLAINS, SWAMP])
        .actions(&[
            ME.casts(AGENT),
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.tapped(PLAINS, 1),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 1),
        ]),
    // The second cascade exiles cards of its own, and offers only those.
    Scenario::new("A cascade that another cascade cast puts a land onto the battlefield too")
        .interaction(&[ELF, AGENT, MUSCLE])
        .battlefield(P0, &[AVERNA, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ELF])
        .library(P0, &[PLAINS, AGENT, SWAMP, MUSCLE, ISLAND])
        .actions(&[
            ME.casts(ELF),
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.chooses(DecisionKind::CastOffer, AGENT),
            stack(3),
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            ME.tapped(PLAINS, 1),
            ME.tapped(SWAMP, 1),
        ]),
    Scenario::new("Two of Averna put two lands onto the battlefield in one cascade")
        .interaction(&[AGENT, MUSCLE, GALLERY])
        .battlefield(P0, &[AVERNA, AVERNA, GALLERY, FOREST, ISLAND, ISLAND])
        .hand(P0, &[AGENT])
        .library(P0, &[PLAINS, SWAMP, MUSCLE, MOUNTAIN])
        .actions(&[
            ME.casts(AGENT),
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.picks_up_to(SWAMP),
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            ME.tapped(PLAINS, 1),
            ME.tapped(SWAMP, 1),
        ]),
    // Averna's ability works as you cascade, not as the spell is cast.
    with_averna("Averna does nothing once it has left before cascade resolves")
        .interaction(&[AGENT, MUSCLE, UNSUMMON])
        .library(P0, &[PLAINS, MUSCLE, MOUNTAIN])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(AGENT),
            stack(2),
            THEM.casts(UNSUMMON),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            ME.controls(PLAINS, 0),
        ]),
    Scenario::new("An opponent's Averna does nothing as you cascade")
        .interaction(&[AGENT, MUSCLE])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[AVERNA])
        .hand(P0, &[AGENT])
        .library(P0, &[PLAINS, MUSCLE, MOUNTAIN])
        .actions(&[
            ME.casts(AGENT),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, MUSCLE),
            ME.controls(PLAINS, 0),
        ]),
    Scenario::new("Averna does nothing for another effect that exiles until a nonland card")
        .interaction(&[BRUNTAR, MUSCLE])
        .battlefield(P0, &[AVERNA, BRUNTAR, FOREST, FOREST])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[PLAINS, MUSCLE, SWAMP])
        .actions(&[
            ME.plays(MOUNTAIN),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, PLAINS, 1),
            ME.has(Zone::Exile, MUSCLE, 1),
        ]),
];
