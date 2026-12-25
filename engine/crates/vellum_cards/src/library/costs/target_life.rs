//! Life added to what a spell costs for what it targets ([`vellum_card::SpellCost::Life`]):
//! "Spells your opponents cast that target this creature cost an additional 3 life to cast."

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

pub const TERROR: &str = names::TERROR_OF_THE_PEAKS;
const BOLT: &str = names::LIGHTNING_BOLT;
const GROUND: &str = props::VANILLA.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

pub const LIFE_FOR_TARGETS: &[Scenario] = &[
    Scenario::new("a spell that targets an opponent's Terror of the Peaks costs 3 life more")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[TERROR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(TERROR),
            // Paid as the spell is cast, before it resolves.
            ME.life(17),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            ME.life(17),
        ]),
    Scenario::new("a spell that targets a player beside Terror of the Peaks costs no life")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[TERROR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.life(20),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("a player's own spell targets their Terror of the Peaks for no life")
        .interaction(&[names::GIANT_GROWTH])
        .hand(P0, &[names::GIANT_GROWTH])
        .battlefield(P0, &[TERROR, names::FOREST])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            Resolve,
            ME.life(20),
            ME.pt(TERROR, 8, 7),
        ]),
    // See CR 119.4: a player with 2 life can't pay 3.
    Scenario::new("a player with 2 life can't target an opponent's Terror of the Peaks")
        .interaction(&[names::MURDER])
        .life(P0, 2)
        .hand(P0, &[names::MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[TERROR, GROUND])
        .actions(&[
            // The other creature is the one target left, so nothing asks.
            ME.casts(names::MURDER),
            Resolve,
            ME.life(2),
            THEM.controls(GROUND, 0),
            THEM.controls(TERROR, 1),
        ]),
    Scenario::new("a player with 3 life pays all of it to target Terror of the Peaks and loses")
        .interaction(&[names::MURDER])
        .life(P0, 3)
        .hand(P0, &[names::MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[TERROR])
        .actions(&[ME.casts(names::MURDER), vellum_scenario_types::wins(THEM)]),
    Scenario::new("a spell with two targets, two Terrors of the Peaks, costs 6 life more")
        .interaction(&[names::ELECTROLYZE])
        .hand(P0, &[names::ELECTROLYZE])
        .library(P0, &[MOUNTAIN])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, names::ISLAND])
        .battlefield(P1, &[TERROR, TERROR])
        .actions(&[
            ME.casts(names::ELECTROLYZE),
            ME.target_count(2),
            ME.targets(TERROR),
            ME.targets(TERROR),
            ME.life(14),
            Resolve,
            ME.life(14),
            ME.has(Zone::Hand, MOUNTAIN, 1),
        ]),
    // Dismember's {B/P}{B/P} may be paid with 4 life, but then 6 life leaves 2, too little for 3.
    Scenario::new("Phyrexian mana is paid with only the life that Terror of the Peaks leaves")
        .interaction(&[names::DISMEMBER])
        .life(P0, 6)
        .hand(P0, &[names::DISMEMBER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[TERROR])
        .actions(&[
            ME.casts(names::DISMEMBER),
            // None and one of the two symbols paid with life, not both.
            ME.deciding(DecisionKind::Mode, 2),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.life(3),
            ME.tapped(SWAMP, 3),
            Resolve,
            THEM.controls(TERROR, 0),
        ]),
];
