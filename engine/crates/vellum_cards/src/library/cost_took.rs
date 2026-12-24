//! What a spell's additional cost chose or discarded, which its effect reads
//! ([`vellum_card::Objects::Paid`]): the power of a creature chosen or of a card revealed in hand,
//! and whether the card discarded was a land card.
//!
//! [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h): "if it's no longer in that
//! zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the
//! object's last known information."

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const EMERGENCE: &str = names::MONSTROUS_EMERGENCE;
const PRIZE: &str = names::GRAB_THE_PRIZE;
const DRAGON: &str = names::SHIVAN_DRAGON;
const GIANT: &str = names::HILL_GIANT;
const WURM: &str = names::CRAW_WURM;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const PEACE: &str = names::REST_IN_PEACE;
const FORK: &str = names::FORK;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// "As an additional cost to cast this spell, choose a creature you control or reveal a creature
/// card from your hand." The spell deals damage equal to that one's power.
pub const CHOSEN_OR_REVEALED: &[Scenario] = &[
    // Craw Wurm is a 6/4, which the 3/3 Hill Giant would not kill.
    Scenario::new("a creature card revealed from hand deals damage equal to its power")
        .interaction(&[DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[WURM])
        .hand(P0, &[EMERGENCE, DRAGON])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(DRAGON),
            ME.has(Zone::Hand, DRAGON, 1),
            Resolve,
            THEM.controls(WURM, 0),
            ME.has(Zone::Hand, DRAGON, 1),
        ]),
    Scenario::new("a creature chosen on the battlefield deals damage equal to its power")
        .interaction(&[DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[BEARS, WURM])
        .hand(P0, &[EMERGENCE, DRAGON])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(GIANT),
            Resolve,
            THEM.controls(WURM, 1),
            ME.controls(GIANT, 1),
            ME.tapped(GIANT, 0),
        ]),
    Scenario::new("a chosen creature that has died has the power it last had")
        .interaction(&[BOLT, DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P0, &[EMERGENCE, DRAGON])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(BEARS),
            ME.picks(GIANT),
            THEM.casts(BOLT),
            THEM.targets(GIANT),
            // Once Lightning Bolt has resolved nobody can respond, so the spell resolves too.
            Resolve,
            ME.controls(GIANT, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("a revealed card that has left the hand has the power it had there")
        .interaction(&[THRILL, DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WURM])
        .hand(P0, &[EMERGENCE, THRILL, DRAGON, ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(DRAGON),
            ME.casts(THRILL),
            ME.picks(DRAGON),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 1),
            Resolve,
            THEM.controls(WURM, 0),
        ]),
];

/// "If the discarded card wasn't a land card, [this spell] deals 2 damage to each opponent."
pub const DISCARDED_KIND: &[Scenario] = &[
    Scenario::new("a nonland card discarded as a cost has the spell deal damage")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(BEARS),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new("a land card discarded as a cost has the spell deal no damage")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(FOREST),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            THEM.life(20),
        ]),
    Scenario::new("a land card that is exiled as it is discarded is still a land card")
        .interaction(&[PEACE])
        .battlefield(P0, &[PEACE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(FOREST),
            ME.has(Zone::Exile, FOREST, 1),
            Resolve,
            THEM.life(20),
        ]),
    // "A copy of a spell ... copies ... decisions made" for it, the cost paid among them: the copy
    // reads the same discarded card (see CR 707.10).
    Scenario::new("a copy of the spell reads the card that was discarded for the original")
        .interaction(&[FORK])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[PRIZE, FORK, BEARS])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(BEARS),
            ME.casts(FORK),
            Resolve,
            Resolve,
            THEM.life(18),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Hand, ISLAND, 4),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(EMERGENCE, CHOSEN_OR_REVEALED), (PRIZE, DISCARDED_KIND)];
