//! Permissions to cast or play cards from a graveyard, from the top of a library and from exile:
//! once on each of your turns for a sacrifice, for a counter off a creature, and once each turn for a
//! card that an ability you controlled exiled ([CR 601.3]). And an effect that lasts until its card
//! is cast from exile ([CR 611.2a]).
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

mod linked;

const ASCENDANCY: &str = names::MAESTROS_ASCENDANCY;
const FALCO: &str = names::FALCO_SPARA_PACTWEAVER;
const EVELYN: &str = names::EVELYN_THE_COVETOUS;
const REVELERS: &str = names::RAKISH_REVELERS;
const ADJUDICATORS: &str = names::SPARAS_ADJUDICATORS;
/// A sorcery that asks nothing: draw two cards and lose 2 life.
const WHISPER: &str = names::NIGHTS_WHISPER;
const BEAR: &str = props::GREEN_CREATURE.card;
/// A creature that costs {4}{R}{R}.
const DRAGON: &str = names::SHIVAN_DRAGON;
const ELK: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
/// A creature that costs {0}, so that its owner has something to do.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;

/// Player 0 casts `card` for what a permission asks beside its other costs.
const fn casts_for_more(card: &'static str) -> Action {
    casts_with(card, Castings::NONE.with_added_way(0))
}

/// Player 0 casts `card` paying `costs`.
const fn casts_with(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Whether player 0 is offered a cast of `card` from `zone`.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

const ASCENDANCIES: &[Scenario] = &[
    Scenario::new("Maestros Ascendancy casts one sorcery a turn for a creature and exiles it")
        .interaction(&[WHISPER])
        .battlefield(
            P0,
            &[
                ASCENDANCY,
                ELK,
                FLIER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[WHISPER, WHISPER])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            casts_for_more(WHISPER),
            ME.picks(ELK),
            ME.has(Zone::Graveyard, ELK, 1),
            Resolve,
            ME.life(18),
            ME.has(Zone::Exile, WHISPER, 1),
            ME.has(Zone::Graveyard, WHISPER, 1),
            // Another creature and the mana are there, and the permission is used.
            castable(Zone::Graveyard, WHISPER, false),
        ]),
    Scenario::new("A second Maestros Ascendancy allows a second cast in the same turn")
        .interaction(&[WHISPER])
        .battlefield(
            P0,
            &[
                ASCENDANCY,
                ASCENDANCY,
                ELK,
                ELK,
                ELK,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[WHISPER, WHISPER, WHISPER])
        .library(P0, &[names::ISLAND; 5])
        .actions(&[
            casts_for_more(WHISPER),
            Resolve,
            casts_for_more(WHISPER),
            Resolve,
            ME.has(Zone::Exile, WHISPER, 2),
            ME.controls(ELK, 1),
            castable(Zone::Graveyard, WHISPER, false),
        ]),
    Scenario::new("A spell Maestros Ascendancy let be cast is exiled when it is countered")
        .interaction(&[WHISPER])
        .battlefield(
            P0,
            &[
                ASCENDANCY,
                ELK,
                ELK,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[WHISPER, WHISPER])
        .hand(P0, &[names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            casts_for_more(WHISPER),
            THEM.casts(COUNTERSPELL),
            ME.life(20),
            ME.has(Zone::Exile, WHISPER, 1),
            ME.controls(ELK, 1),
            castable(Zone::Graveyard, WHISPER, false),
        ]),
    Scenario::new("Maestros Ascendancy asks for a creature to sacrifice")
        .interaction(&[WHISPER])
        .hand(P0, &[names::ISLAND])
        .battlefield(P0, &[ASCENDANCY, names::SWAMP, names::SWAMP])
        .graveyard(P0, &[WHISPER])
        .actions(&[castable(Zone::Graveyard, WHISPER, false)]),
    Scenario::new("Maestros Ascendancy lets nothing be cast on another player's turn")
        .interaction(&[names::OPT, WHISPER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ASCENDANCY, ELK, names::ISLAND, names::ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .graveyard(P0, &[names::OPT])
        .hand(P1, &[WHISPER])
        .battlefield(P1, &[names::SWAMP, names::SWAMP])
        .actions(&[
            THEM.casts(WHISPER),
            castable(Zone::Graveyard, names::OPT, false),
        ]),
];

const PACTWEAVER: &[Scenario] = &[
    Scenario::new("Falco Spara casts the top card for a counter from a creature its player picks")
        .permanents(
            P0,
            &[
                Permanent::new(FALCO).counters(CounterKind::Shield, 1),
                Permanent::new(ELK).counters(CounterKind::PlusOne, 1),
            ],
        )
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .library(P0, &[BEAR, FLIER])
        .actions(&[
            casts_for_more(BEAR),
            ME.picks(ELK),
            ME.counters(ELK, CounterKind::PlusOne, 0),
            ME.counters(FALCO, CounterKind::Shield, 1),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
    Scenario::new("Falco Spara casts as many spells as there are counters to remove")
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 2)],
        )
        .battlefield(P0, &[names::FOREST; 6])
        .library(P0, &[BEAR, BEAR, BEAR, BEAR])
        .actions(&[
            casts_for_more(BEAR),
            Resolve,
            casts_for_more(BEAR),
            Resolve,
            ME.controls(BEAR, 2),
            ME.counters(FALCO, CounterKind::Shield, 0),
            castable(Zone::Library, BEAR, false),
        ]),
    Scenario::new("Falco Spara asks no more of X than the spell does beside another permission")
        .interaction(&[names::GLARB_CALAMITYS_AUGUR, names::ENDLESS_ONE])
        .permanents(
            P0,
            &[
                Permanent::new(FALCO).counters(CounterKind::Shield, 1),
                Permanent::new(names::GLARB_CALAMITYS_AUGUR),
            ],
        )
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .library(P0, &[names::ENDLESS_ONE, FLIER])
        .actions(&[
            // Glarb asks for mana value 4 or greater, which two Forests can't pay for.
            casts_for_more(names::ENDLESS_ONE),
            ME.x(2),
            ME.counters(FALCO, CounterKind::Shield, 0),
            Resolve,
            ME.pt(names::ENDLESS_ONE, 2, 2),
        ]),
    Scenario::new("Falco Spara casts a card with morph face down for a counter too")
        .interaction(&[names::WITNESS_OF_THE_AGES])
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
        )
        .battlefield(P0, &[names::ISLAND; 3])
        .library(P0, &[names::WITNESS_OF_THE_AGES, FLIER])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::WITNESS_OF_THE_AGES,
                face: FaceIx::DOWN,
                costs: Castings::NONE.with_added_way(0),
            },
            ME.counters(FALCO, CounterKind::Shield, 0),
            Resolve,
            ME.face_down(names::WITNESS_OF_THE_AGES, 1),
        ]),
    // Shivan Dragon costs {4}{R}{R}, which five lands with one Mountain can't pay.
    Scenario::new("Falco Spara's counter is paid with one mana of each color for the mana cost")
        .interaction(&[names::LEYLINE_OF_MUTATION, DRAGON])
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
        )
        .battlefield(
            P0,
            &[
                names::LEYLINE_OF_MUTATION,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .library(P0, &[DRAGON, FLIER])
        .actions(&[
            casts_with(DRAGON, Castings::NONE.with_keyed(2).with_added_way(0)),
            ME.counters(FALCO, CounterKind::Shield, 0),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::FOREST, 1),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    // The Citadel's permission costs life, and is not the one this cast uses.
    Scenario::new("Falco Spara's counter alone pays for a creature that Aluren makes free")
        .interaction(&[names::ALUREN, names::BOLASS_CITADEL])
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
        )
        .battlefield(P0, &[names::ALUREN, names::BOLASS_CITADEL])
        .library(P0, &[BEAR, FLIER])
        .actions(&[
            casts_with(BEAR, Castings::NONE.with_free().with_added_way(0)),
            ME.counters(FALCO, CounterKind::Shield, 0),
            Resolve,
            ME.controls(BEAR, 1),
            ME.life(20),
        ]),
    Scenario::new("Falco Spara's counter is paid with the emerge that Herigast gives the spell")
        .interaction(&[names::HERIGAST_ERUPTING_NULLKITE, names::HILL_GIANT])
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
        )
        .battlefield(
            P0,
            &[
                names::HERIGAST_ERUPTING_NULLKITE,
                BEAR,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .library(P0, &[names::HILL_GIANT, FLIER])
        .actions(&[
            casts_with(
                names::HILL_GIANT,
                Castings::NONE.with_emerge().with_added_way(0),
            ),
            ME.picks(BEAR),
            ME.counters(FALCO, CounterKind::Shield, 0),
            ME.has(Zone::Graveyard, BEAR, 1),
            ME.tapped(names::MOUNTAIN, 2),
            Resolve,
            ME.controls(names::HILL_GIANT, 1),
        ]),
    // The game numbers the ways to pay: 0 is Maestros Ascendancy's sacrifice, 1 and 2 are the two
    // ways to forage, 3 is Kotis's three exiled cards and 4 is Falco Spara's counter.
    Scenario::new("A game of four permissions casts one spell by each of their five costs")
        .interaction(&[
            ASCENDANCY,
            names::OSTEOMANCER_ADEPT,
            names::KOTIS_SIBSIG_CHAMPION,
            names::GOLDEN_EGG,
            names::SHIELD_SPHERE,
            WHISPER,
        ])
        .permanents(
            P0,
            &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
        )
        .battlefield(
            P0,
            &[
                ASCENDANCY,
                names::OSTEOMANCER_ADEPT,
                names::KOTIS_SIBSIG_CHAMPION,
                names::GOLDEN_EGG,
                ELK,
                names::FOREST,
                names::FOREST,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(
            P0,
            &[
                BEAR,
                WHISPER,
                names::SHIELD_SPHERE,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P0, &[THOPTER, FLIER, FLIER, FLIER])
        .actions(&[
            ME.activates(names::OSTEOMANCER_ADEPT, 0),
            Resolve,
            casts_with(THOPTER, Castings::NONE.with_added_way(4)),
            ME.counters(FALCO, CounterKind::Shield, 0),
            Resolve,
            casts_with(WHISPER, Castings::NONE.with_added_way(0)),
            ME.picks(ELK),
            ME.has(Zone::Graveyard, ELK, 1),
            Resolve,
            ME.has(Zone::Exile, WHISPER, 1),
            casts_with(names::SHIELD_SPHERE, Castings::NONE.with_added_way(2)),
            ME.has(Zone::Graveyard, names::GOLDEN_EGG, 1),
            Resolve,
            Resolve,
            ME.counters(names::SHIELD_SPHERE, CounterKind::Finality, 1),
            casts_with(BEAR, Castings::NONE.with_added_way(1)),
            ME.picks(names::PLAINS),
            ME.picks(names::PLAINS),
            ME.picks(ELK),
            ME.has(Zone::Exile, ELK, 1),
            Resolve,
            Resolve,
            ME.counters(BEAR, CounterKind::Finality, 1),
            // The Golden Egg and the last two Plains are the only other cards left.
            casts_with(THOPTER, Castings::NONE.with_added_way(3)),
            ME.has(Zone::Exile, names::GOLDEN_EGG, 1),
            ME.has(Zone::Exile, names::PLAINS, 4),
            Resolve,
            Resolve,
            ME.controls(THOPTER, 2),
            ME.counters(names::KOTIS_SIBSIG_CHAMPION, CounterKind::PlusOne, 6),
        ]),
    Scenario::new("Falco Spara lets no opponent cast the top card of their library")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(FALCO)])
        .permanents(P1, &[Permanent::new(ELK).counters(CounterKind::PlusOne, 1)])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[names::ISLAND])
        .library(P1, &[BEAR, FLIER])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P1,
            zone: Zone::Library,
            card: BEAR,
            available: false,
        })]),
    Scenario::new("A counter on an opponent's creature or on no creature pays Falco Spara nothing")
        .permanents(P0, &[Permanent::new(FALCO)])
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .permanents(P1, &[Permanent::new(ELK).counters(CounterKind::PlusOne, 1)])
        .hand(P0, &[names::ISLAND])
        .library(P0, &[BEAR, FLIER])
        .actions(&[castable(Zone::Library, BEAR, false)]),
];

const EVELYNS: &[Scenario] = &[
    Scenario::new("Evelyn casts one of the cards she exiled with mana of any color")
        .hand(P0, &[EVELYN])
        .battlefield(P0, &[names::SWAMP; 9])
        .library(P0, &[ELK])
        .library(P1, &[BEAR])
        .actions(&[
            ME.casts(EVELYN),
            Resolve,
            Resolve,
            castable(Zone::Exile, ELK, true),
            ME.casts(BEAR),
            Resolve,
            ME.controls(BEAR, 1),
            // Two Swamps are left, and the one card of the turn is played.
            castable(Zone::Exile, ELK, false),
            ME.has(Zone::Exile, ELK, 1),
        ]),
    Scenario::new("Evelyn plays a land she exiled as her one card of the turn")
        .hand(P0, &[EVELYN, THOPTER])
        .battlefield(P0, &[names::SWAMP; 7])
        .library(P0, &[names::FOREST])
        .library(P1, &[BEAR])
        .actions(&[
            ME.casts(EVELYN),
            Resolve,
            Resolve,
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
            castable(Zone::Exile, BEAR, false),
        ]),
    Scenario::new("Evelyn plays nothing that another player's Evelyn exiled")
        .hand(P0, &[THOPTER])
        .battlefield(P0, &[EVELYN, names::SWAMP, names::SWAMP])
        .library(P0, &[BEAR])
        .hand(P1, &[EVELYN])
        .battlefield(P1, &[names::SWAMP; 5])
        .library(P1, &[ELK])
        .actions(&[
            ME.passes(),
            THEM.casts(EVELYN),
            Resolve,
            ME.has(Zone::Exile, BEAR, 1),
            castable(Zone::Exile, BEAR, false),
            castable(Zone::Exile, ELK, false),
        ]),
];

const REVELRY: &[Scenario] = &[
    Scenario::new("Rakish Revelers is cast from exile on a later turn")
        .hand(P0, &[REVELERS])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(REVELERS, 1),
            ME.targets(names::ISLAND),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(REVELERS),
            Resolve,
            Resolve,
            ME.controls(REVELERS, 1),
        ]),
    Scenario::new("The land Rakish Revelers gives red mana pays for the Revelers and loses it")
        .hand(P0, &[REVELERS])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(REVELERS, 1),
            ME.targets(names::ISLAND),
            Resolve,
            ME.has(Zone::Exile, REVELERS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            // The Island is the only source of {R}.
            ME.casts(REVELERS),
            Resolve,
            Resolve,
            ME.controls(REVELERS, 1),
            ME.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("The land Rakish Revelers gives red mana has none once the Revelers are cast")
        .interaction(&[names::LIGHTNING_BOLT])
        .hand(P0, &[REVELERS, names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.activates(REVELERS, 1),
            ME.targets(names::ISLAND),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            castable(Zone::Hand, names::LIGHTNING_BOLT, true),
            ME.casts(REVELERS),
            Resolve,
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            castable(Zone::Hand, names::LIGHTNING_BOLT, false),
        ]),
    Scenario::new("The land keeps the red mana when the Revelers leave exile without being cast")
        .interaction(&[names::LIGHTNING_BOLT, names::RIFTSWEEPER])
        .hand(P0, &[REVELERS, names::LIGHTNING_BOLT, names::RIFTSWEEPER])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.activates(REVELERS, 1),
            ME.targets(names::ISLAND),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(names::RIFTSWEEPER),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            advance_to(5, TurnStep::PrecombatMain),
            castable(Zone::Hand, names::LIGHTNING_BOLT, true),
        ]),
];

const ADJUDICATION: &[Scenario] = &[
    Scenario::new("A creature Spara's Adjudicators named blocks no attacker this turn")
        .hand(P0, &[ADJUDICATORS])
        .battlefield(
            P0,
            &[
                ELK,
                names::FOREST,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(ADJUDICATORS),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            // The Bear is no blocker to declare, so the 2 damage is dealt.
            advance_to(2, TurnStep::Upkeep),
            THEM.life(18),
            ME.controls(ELK, 1),
        ]),
    Scenario::new("A creature Spara's Adjudicators named attacks nobody in its controller's turn")
        .hand(P0, &[ADJUDICATORS])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[BEAR])
        .library(P0, &[names::ISLAND; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(ADJUDICATORS),
            Resolve,
            Resolve,
            // Player 1 is asked for no attacker on turn 2.
            advance_to(3, TurnStep::PrecombatMain),
            ME.life(20),
        ]),
];

const EXECUTIONER: &str = names::RISEN_EXECUTIONER;
const WARBRINGER: &str = names::WARBRINGER;
const BRAWLER: &str = names::SCREAMREACH_BRAWLER;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Choose the card's printed graveyard permission or its dash cost (see CR 601.2b).
const fn printed_option(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

const EXECUTIONERS: &[Scenario] = &[
    Scenario::new("Risen Executioner is the last card in its graveyard")
        .graveyard(P0, &[EXECUTIONER])
        .graveyard(P1, &[BEAR])
        .battlefield(P0, &[SWAMP; 4])
        .actions(&[
            printed_option(EXECUTIONER),
            ME.tapped(SWAMP, 4),
            Resolve,
            ME.controls(EXECUTIONER, 1),
            ME.pt(EXECUTIONER, 4, 3),
        ]),
    Scenario::new(
        "A second Risen Executioner in the graveyard costs one more and a land costs nothing",
    )
    .graveyard(P0, &[EXECUTIONER, SWAMP, EXECUTIONER])
    .battlefield(P0, &[SWAMP; 5])
    .actions(&[
        printed_option(EXECUTIONER),
        ME.tapped(SWAMP, 5),
        Resolve,
        ME.controls(EXECUTIONER, 1),
        ME.has(Zone::Graveyard, EXECUTIONER, 1),
    ]),
    Scenario::new("Four mana cannot pay for Risen Executioner beside a creature card")
        .hand(P0, &[THOPTER])
        .graveyard(P0, &[EXECUTIONER, BEAR])
        .battlefield(P0, &[SWAMP; 4])
        .actions(&[castable(Zone::Graveyard, EXECUTIONER, false)]),
    Scenario::new("Jet Medallion removes one mana from the increased graveyard cost")
        .interaction(&[names::JET_MEDALLION])
        .graveyard(P0, &[EXECUTIONER, BEAR, ELK])
        .battlefield(
            P0,
            &[names::JET_MEDALLION, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .actions(&[
            printed_option(EXECUTIONER),
            ME.tapped(SWAMP, 5),
            Resolve,
            ME.controls(EXECUTIONER, 1),
        ]),
    Scenario::new(
        "Risen Executioner from hand ignores the graveyard and helps only other friendly Zombies",
    )
    .interaction(&[names::GRAVECRAWLER])
    .hand(P0, &[EXECUTIONER])
    .graveyard(P0, &[BEAR])
    .battlefield(P0, &[names::GRAVECRAWLER, SWAMP, SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[names::GRAVECRAWLER])
    .actions(&[
        ME.casts(EXECUTIONER),
        ME.tapped(SWAMP, 4),
        Resolve,
        ME.pt(EXECUTIONER, 4, 3),
        ME.pt(names::GRAVECRAWLER, 3, 2),
        THEM.pt(names::GRAVECRAWLER, 2, 1),
    ]),
];

const DASH_COSTS: &[Scenario] = &[
    Scenario::new("Warbringer cannot reduce its own dash cost or use the opponent's reduction")
        .hand(P0, &[WARBRINGER, THOPTER])
        .battlefield(P0, &[MOUNTAIN; 2])
        .battlefield(P1, &[WARBRINGER])
        .actions(&[castable(Zone::Hand, WARBRINGER, false)]),
    Scenario::new("Warbringer leaves the normal cost of a creature with dash unchanged")
        .interaction(&[BRAWLER])
        .hand(P0, &[BRAWLER])
        .battlefield(P0, &[WARBRINGER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(BRAWLER),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.controls(BRAWLER, 1),
        ]),
    Scenario::new("A reduced dash still costs red mana")
        .interaction(&[BRAWLER])
        .hand(P0, &[BRAWLER, THOPTER])
        .battlefield(P0, &[WARBRINGER, SWAMP])
        .actions(&[castable(Zone::Hand, BRAWLER, false)]),
    Scenario::new("A creature dashed for one red mana attacks and returns to hand")
        .interaction(&[BRAWLER])
        .hand(P0, &[BRAWLER])
        .battlefield(P0, &[WARBRINGER, MOUNTAIN])
        .library(P1, &[SWAMP; 3])
        .actions(&[
            printed_option(BRAWLER),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAWLER),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.life(18),
            ME.controls(BRAWLER, 1),
            Resolve,
            ME.has(Zone::Hand, BRAWLER, 1),
            ME.controls(WARBRINGER, 1),
        ]),
    Scenario::new("Two Warbringers remove all three generic mana from a dash cost")
        .interaction(&[names::SPRINTING_WARBRUTE])
        .hand(P0, &[names::SPRINTING_WARBRUTE])
        .battlefield(P0, &[WARBRINGER, WARBRINGER, MOUNTAIN])
        .actions(&[
            printed_option(names::SPRINTING_WARBRUTE),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            ME.controls(names::SPRINTING_WARBRUTE, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXECUTIONER, EXECUTIONERS),
    (WARBRINGER, DASH_COSTS),
    (ASCENDANCY, ASCENDANCIES),
    (FALCO, PACTWEAVER),
    (EVELYN, EVELYNS),
    (REVELERS, REVELRY),
    (ADJUDICATORS, ADJUDICATION),
    (linked::DAWNHAND, linked::FOR_COUNTERS),
    (linked::MARALEN, linked::FREE_ONCE),
];
