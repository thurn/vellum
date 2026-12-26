//! Spells with a cycling ability cast from a graveyard ([`vellum_card::Governed::CastFromGraveyard`]
//! of [`vellum_card::Filter::HasCycling`]), and cards with one exiled instead of being put there
//! unless they were cycled ([`vellum_card::Replaced::PutIntoNotCycled`]).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const SARCOPHAGUS: &str = names::ABANDONED_SARCOPHAGUS;
/// "Draw two cards", an instant for {3}{U} with "Cycling {U}", its second ability.
const ILLUMINATION: &str = names::HIEROGLYPHIC_ILLUMINATION;
/// A 2/3 for {3}{U} with "Cycling {2}", its only ability.
const AVEN: &str = names::KEENEYE_AVEN;
/// "Mountaincycling {2}": a typecycling ability is a cycling ability.
const GIGAS: &str = names::HILL_GIGAS;
/// "As an additional cost to cast this spell, discard a card. Draw two cards."
const VOICE: &str = names::TORMENTING_VOICE;
/// "Mill two cards. Draw a card."
const NOTE: &str = names::MENTAL_NOTE;
const CANCEL: &str = names::CANCEL;
/// "Destroy target creature."
const MURDER: &str = names::MURDER;
/// A vanilla 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Whether `player` is offered a cast of `card` from their graveyard.
const fn castable(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Graveyard,
        card,
        available,
    })
}

/// Only the discard that pays for a card's own cycling ability is cycling it.
const EXILED_UNLESS_CYCLED: &[Scenario] = &[
    Scenario::new("a cycled instant is cast from the graveyard before its cycling resolves")
        .interaction(&[ILLUMINATION])
        .battlefield(P0, &[SARCOPHAGUS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ILLUMINATION])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(ILLUMINATION, 1),
            ME.has(Zone::Graveyard, ILLUMINATION, 1),
            ME.casts(ILLUMINATION),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, ILLUMINATION, 1),
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("a typecycled card is put into the graveyard under Abandoned Sarcophagus")
        .interaction(&[GIGAS])
        .battlefield(P0, &[SARCOPHAGUS, ISLAND, ISLAND])
        .hand(P0, &[GIGAS])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(GIGAS, 0),
            ME.has(Zone::Graveyard, GIGAS, 1),
            ME.has(Zone::Exile, GIGAS, 0),
        ]),
    Scenario::new("a card with cycling discarded for another cost is exiled")
        .interaction(&[VOICE, AVEN])
        .battlefield(P0, &[SARCOPHAGUS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[VOICE, AVEN, BEARS])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(VOICE),
            ME.picks(AVEN),
            ME.has(Zone::Exile, AVEN, 1),
            ME.has(Zone::Graveyard, AVEN, 0),
        ]),
    Scenario::new("a card with cycling is exiled instead of being milled")
        .interaction(&[NOTE, AVEN])
        .battlefield(P0, &[SARCOPHAGUS, ISLAND])
        .hand(P0, &[NOTE])
        .library(P0, &[AVEN, BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.has(Zone::Exile, AVEN, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, NOTE, 1),
        ]),
    Scenario::new("a countered spell with cycling cast from the graveyard is exiled")
        .interaction(&[AVEN, CANCEL])
        .battlefield(P0, &[SARCOPHAGUS, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[AVEN])
        .hand(P1, &[CANCEL])
        .actions(&[
            ME.casts(AVEN),
            THEM.casts(CANCEL),
            ME.has(Zone::Exile, AVEN, 1),
            THEM.has(Zone::Graveyard, CANCEL, 1),
        ]),
    Scenario::new("a creature with typecycling that dies is exiled")
        .interaction(&[GIGAS, MURDER])
        .battlefield(P0, &[SARCOPHAGUS, GIGAS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[ME.casts(MURDER), Resolve, ME.has(Zone::Exile, GIGAS, 1)]),
    Scenario::new("an opponent's card with cycling goes to their graveyard")
        .interaction(&[AVEN, MURDER])
        .battlefield(P0, &[SARCOPHAGUS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[AVEN])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            THEM.has(Zone::Graveyard, AVEN, 1),
        ]),
    Scenario::new("an opponent may not cast cards with cycling from their graveyard")
        .interaction(&[AVEN])
        .battlefield(P0, &[SARCOPHAGUS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P1, &[AVEN])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            castable(THEM, AVEN, false),
        ]),
    Scenario::new("only cards with cycling are cast from the graveyard and none is cycled there")
        .interaction(&[AVEN, GIGAS])
        .battlefield(
            P0,
            &[
                SARCOPHAGUS,
                ISLAND,
                ISLAND,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .graveyard(P0, &[AVEN, GIGAS, BEARS])
        .actions(&[
            castable(ME, AVEN, true),
            castable(ME, GIGAS, true),
            castable(ME, BEARS, false),
            ME.can_activate(AVEN, false),
            ME.can_activate(GIGAS, false),
            ME.casts(GIGAS),
            Resolve,
            ME.controls(GIGAS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SARCOPHAGUS, EXILED_UNLESS_CYCLED)];
