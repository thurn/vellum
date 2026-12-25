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

const ASCENDANCY: &str = names::MAESTROS_ASCENDANCY;
const FALCO: &str = names::FALCO_SPARA_PACTWEAVER;
const EVELYN: &str = names::EVELYN_THE_COVETOUS;
const REVELERS: &str = names::RAKISH_REVELERS;
const ADJUDICATORS: &str = names::SPARAS_ADJUDICATORS;
/// A sorcery that asks nothing: draw two cards and lose 2 life.
const WHISPER: &str = names::NIGHTS_WHISPER;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
/// A creature that costs {0}, so that its owner has something to do.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;

/// Player 0 casts `card` for what a permission asks beside its other costs.
const fn casts_for_more(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_added_way(0),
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

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASCENDANCY, ASCENDANCIES),
    (FALCO, PACTWEAVER),
    (EVELYN, EVELYNS),
    (REVELERS, REVELRY),
    (ADJUDICATORS, ADJUDICATION),
];
