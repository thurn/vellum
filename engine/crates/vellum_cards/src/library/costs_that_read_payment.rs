//! Costs that untap permanents, and effects that read what a cost or an activation was paid with
//! ([CR 601.2h]): "The player pays the total cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, stack, wins};

use crate::{names, props};

const FOUNTAIN: &str = names::HALO_FOUNTAIN;
const FIXER: &str = names::JETMIRS_FIXER;
const PARAGON: &str = names::PARAGON_OF_MODERNITY;
const RHOX: &str = names::SECURITY_RHOX;
const EXPLOSION: &str = names::CORPSE_EXPLOSION;
const PILGRIM: &str = names::AVACYNS_PILGRIM;
const JEWEL: &str = names::THE_ENIGMA_JEWEL;
const GOYF: &str = names::TARMOGOYF;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = props::GREEN_CREATURE.card;
const TREASURE: &str = "Treasure Token";
/// The card that makes the Treasures a scenario starts with.
const MAKER: &str = names::STRIKE_IT_RICH;
const CITIZEN: &str = "Citizen Token";
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const TAPPED_BEARS: Permanent = Permanent::new(BEARS).tapped();
const LAND: Permanent = Permanent::new(PLAINS);

/// "Untap two tapped creatures you control" ([CR 701.26b]): "Only tapped permanents can be
/// untapped." A creature tapped for the ability's mana is one, since mana abilities are activated
/// before costs are paid (see CR 601.2g).
///
/// [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b
const UNTAPS: &[Scenario] = &[
    Scenario::new("Avacyn's Pilgrim is tapped for Halo Fountain's mana and untapped for its cost")
        .interaction(&[PILGRIM])
        .battlefield(P0, &[FOUNTAIN, PILGRIM])
        .actions(&[
            ME.activates(FOUNTAIN, 0),
            ME.tapped(PILGRIM, 0),
            ME.tapped(FOUNTAIN, 1),
            Resolve,
            ME.controls(CITIZEN, 1),
        ]),
    Scenario::new("Halo Fountain untaps two tapped creatures to draw a card")
        .permanents(
            P0,
            &[
                Permanent::new(FOUNTAIN),
                TAPPED_BEARS,
                TAPPED_BEARS,
                LAND,
                LAND,
            ],
        )
        .library(P0, &[SWAMP])
        .actions(&[
            ME.activates(FOUNTAIN, 1),
            ME.tapped(BEARS, 0),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    Scenario::new("Halo Fountain untaps fifteen tapped creatures to win the game")
        .permanents(
            P0,
            &[
                Permanent::new(FOUNTAIN),
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .actions(&[
            ME.activates(FOUNTAIN, 2),
            ME.tapped(BEARS, 0),
            Resolve,
            wins(ME),
        ]),
];

/// "If mana from a Treasure was spent to activate this ability" ([CR 106.3]): "If mana is produced
/// by an ability, the source of that mana is the source of that ability". A copy of the ability was
/// never activated (see CR 707.10).
///
/// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
const FROM_A_TREASURE: &[Scenario] = &[
    Scenario::new("One mana from a Treasure puts a counter on Jetmir's Fixer")
        .interaction(&[MAKER])
        .graveyard(P0, &[MAKER])
        .permanents(
            P0,
            &[
                Permanent::new(FIXER),
                Permanent::new(MOUNTAIN),
                Permanent::token(TREASURE),
            ],
        )
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 1),
            ME.pt(FIXER, 3, 3),
        ]),
    Scenario::new("Mana from lands gives Jetmir's Fixer +1/+1")
        .battlefield(P0, &[FIXER, MOUNTAIN, FOREST])
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 0),
            ME.pt(FIXER, 3, 3),
        ]),
    Scenario::new("A copy of Jetmir's Fixer's ability had no mana from a Treasure spent on it")
        .interaction(&[JEWEL, MAKER])
        .graveyard(P0, &[MAKER])
        .permanents(
            P0,
            &[
                Permanent::new(FIXER),
                Permanent::new(JEWEL).transformed(),
                Permanent::new(MOUNTAIN),
                Permanent::token(TREASURE),
            ],
        )
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            stack(2),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 0),
            ME.pt(FIXER, 3, 3),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 1),
            ME.pt(FIXER, 4, 4),
        ]),
];

/// "If exactly three colors of mana were spent to activate this ability".
const THREE_COLORS: &[Scenario] = &[
    Scenario::new("Three colors of mana put a counter on Paragon of Modernity")
        .battlefield(P0, &[PARAGON, MOUNTAIN, FOREST, PLAINS])
        .actions(&[
            ME.activates(PARAGON, 0),
            Resolve,
            ME.counters(PARAGON, CounterKind::PlusOne, 1),
            ME.pt(PARAGON, 3, 3),
        ]),
    Scenario::new("Two colors of mana give Paragon of Modernity +1/+1")
        .battlefield(P0, &[PARAGON, MOUNTAIN, MOUNTAIN, PLAINS])
        .actions(&[
            ME.activates(PARAGON, 0),
            Resolve,
            ME.counters(PARAGON, CounterKind::PlusOne, 0),
            ME.pt(PARAGON, 3, 3),
        ]),
];

/// "Spend only mana produced by Treasures to cast it this way" ([CR 118.9]): "Some spells have
/// alternative costs."
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
const ONLY_TREASURES: &[Scenario] =
    &[
        Scenario::new("Security Rhox is cast for {R}{G} with two Treasures beside two lands")
            .interaction(&[MAKER])
            .graveyard(P0, &[MAKER])
            .permanents(
                P0,
                &[
                    Permanent::new(MOUNTAIN),
                    Permanent::new(FOREST),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                ],
            )
            .hand(P0, &[RHOX])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: RHOX,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.controls(TREASURE, 0),
                ME.tapped(MOUNTAIN, 0),
                ME.tapped(FOREST, 0),
                Resolve,
                ME.controls(RHOX, 1),
            ]),
    ];

/// "Damage equal to the exiled card's power" ([CR 608.2h]): "the effect uses the object's last
/// known information", which is what the card was in the graveyard.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const EXILED_POWER: &[Scenario] = &[
    Scenario::new("Corpse Explosion deals damage equal to the power of the card it exiled")
        .interaction(&[GIANT])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[GIANT, BEARS])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[BEARS, FOREST])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            THEM.controls(GIANT, 1),
            THEM.controls(BEARS, 0),
        ]),
    // In the graveyard its power is 2, for a land and a creature card. In exile it would be 1.
    Scenario::new("Corpse Explosion reads Tarmogoyf's power as it was in the graveyard")
        .interaction(&[GOYF])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[GOYF, FOREST])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.has(Zone::Exile, GOYF, 1),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Corpse Explosion asks which creature card to exile")
        .interaction(&[GIANT])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[GIANT])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[BEARS, GIANT])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.chooses(DecisionKind::ChooseObject, GIANT),
            Resolve,
            THEM.controls(GIANT, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FOUNTAIN, UNTAPS),
    (FIXER, FROM_A_TREASURE),
    (PARAGON, THREE_COLORS),
    (RHOX, ONLY_TREASURES),
    (EXPLOSION, EXILED_POWER),
];
