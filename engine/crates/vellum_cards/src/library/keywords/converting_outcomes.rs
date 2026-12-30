//! What converts a permanent beyond a plain instruction to: life nobody lost, excess damage dealt
//! on to a creature's controller ([CR 120.4a]), a keyword chosen at random, a card played that the
//! permanent exiled, and a reflexive ability of the face that has just been turned down
//! ([CR 603.12]).
//!
//! [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312

use vellum_card::{CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 3/3 with no abilities.
const GIANT: &str = names::HILL_GIANT;
/// A {1}{W} instant: "You gain 3 life. Draw a card."
const REVITALIZE: &str = names::REVITALIZE;
/// A {1}{W} instant that creates two 1/1 creature tokens.
const RAISE: &str = names::RAISE_THE_ALARM;
/// An artifact with mana value 2.
const TWO: &str = names::MIND_STONE;
/// An artifact with mana value 3.
const THREE: &str = names::WORN_POWERSTONE;
/// An artifact with mana value 5.
const FIVE: &str = names::GILDED_LOTUS;

const TORMENTOR: &str = names::BLITZWING_CRUEL_TORMENTOR;
const ASSAILANT: &str = names::BLITZWING_ADAPTIVE_ASSAILANT;
const VETERAN: &str = names::FLAMEWAR_BRASH_VETERAN;
const OPERATIVE: &str = names::FLAMEWAR_STREETWISE_OPERATIVE;
const TYRANT: &str = names::MEGATRON_TYRANT;
const FORCE: &str = names::MEGATRON_DESTRUCTIVE_FORCE;
const STRATEGIST: &str = names::PROWL_STOIC_STRATEGIST;
const PURSUIT: &str = names::PROWL_PURSUIT_VEHICLE;
const MEDIC: &str = names::RATCHET_FIELD_MEDIC;
const RACER: &str = names::RATCHET_RESCUE_RACER;
const SPY: &str = names::SOUNDWAVE_SONIC_SPY;
const CAPTAIN: &str = names::SOUNDWAVE_SUPERIOR_CAPTAIN;
const RAVAGE: &str = "Ravage";
const LASERBEAK: &str = "Laserbeak";
const SOLDIER: &str = "Soldier Token";

/// "Loses life equal to the life that player lost this turn. If no life is lost this way, convert"
/// it: the life lost is counted whatever the player gained, and with none of it nothing is lost.
const LIFE: &[Scenario] = &[
    Scenario::new("a player who lost life this turn loses that much again and nothing converts")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(TORMENTOR).tapped(), Permanent::new(MOUNTAIN)],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(14),
            ME.controls(TORMENTOR, 1),
        ]),
    Scenario::new("a permanent converts when the player lost no life to lose again")
        .permanents(P0, &[Permanent::new(TORMENTOR).tapped()])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(20),
            ME.controls(ASSAILANT, 1),
        ]),
];

/// "Choose flying or indestructible at random": the same moment under two seeds, one for each.
/// The creature survives a spell that destroys artifacts only if it was given indestructible.
const fn chosen_at_random(name: &'static str, seed: u64, survivors: &'static [Action]) -> Scenario {
    Scenario::new(name)
        .interaction(&[names::SHATTER])
        .seed(seed)
        .permanents(
            P0,
            const {
                &[
                    Permanent::new(TORMENTOR).transformed(),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                ]
            },
        )
        .hand(P0, &[names::SHATTER])
        .actions(survivors)
}

const SEED_INDESTRUCTIBLE: u64 = 2;
const SEED_FLYING: u64 = 1;

const AT_RANDOM: &[Scenario] = &[
    chosen_at_random(
        "a keyword chosen at random is indestructible under one seed",
        SEED_INDESTRUCTIBLE,
        &[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.casts(names::SHATTER),
            Resolve,
            ME.controls(ASSAILANT, 1),
        ],
    ),
    chosen_at_random(
        "a keyword chosen at random is not indestructible under another seed",
        SEED_FLYING,
        &[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.casts(names::SHATTER),
            Resolve,
            ME.controls(ASSAILANT, 0),
        ],
    ),
];

/// "Exile that many cards from the top of your library face down. Put an intel counter on each of
/// them", and "all exiled cards you own with intel counters on them" come back, no others.
const INTEL: &[Scenario] = &[
    Scenario::new("cards exiled face down with intel counters come back from the other face")
        .permanents(
            P0,
            &[Permanent::new(VETERAN).transformed(), Permanent::new(SWAMP)],
        )
        .hand(P0, &[MOUNTAIN])
        .exile(P0, &[PLAINS])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OPERATIVE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.controls(VETERAN, 1),
            ME.has_cards(Zone::Exile, 3),
            ME.activates(VETERAN, 1),
            Resolve,
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.has(Zone::Exile, PLAINS, 1),
        ]),
    Scenario::new("an artifact sacrificed puts a counter on the permanent it converts")
        .interaction(&[TWO])
        .battlefield(P0, &[VETERAN, TWO])
        .actions(&[
            ME.activates(VETERAN, 0),
            Resolve,
            ME.controls(OPERATIVE, 1),
            ME.counters(OPERATIVE, CounterKind::PlusOne, 1),
            ME.pt(OPERATIVE, 3, 2),
        ]),
];

const VEHICLE_ATTACKS: [Action; 3] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(FORCE),
];

/// "If excess damage would be dealt to that creature this way, instead that damage is dealt to that
/// creature's controller and you convert" it. Whether there is excess is settled before anything
/// prevents the damage: "The damage may be modified by replacement or prevention effects."
const EXCESS: &[Scenario] = &[
    Scenario::new("excess damage is dealt to the creature's controller and converts its source")
        .interaction(&[FIVE, GIANT])
        .permanents(
            P0,
            &[Permanent::new(TYRANT).transformed(), Permanent::new(FIVE)],
        )
        .battlefield(P1, &[GIANT])
        .actions(&[
            VEHICLE_ATTACKS[0],
            VEHICLE_ATTACKS[1],
            VEHICLE_ATTACKS[2],
            Resolve,
            ME.yes(),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.life(18),
            ME.controls(TYRANT, 1),
        ]),
    Scenario::new("exactly lethal damage has no excess and converts nothing")
        .interaction(&[THREE, GIANT])
        .permanents(
            P0,
            &[Permanent::new(TYRANT).transformed(), Permanent::new(THREE)],
        )
        .battlefield(P1, &[GIANT])
        .actions(&[
            VEHICLE_ATTACKS[0],
            VEHICLE_ATTACKS[1],
            VEHICLE_ATTACKS[2],
            Resolve,
            ME.yes(),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.life(20),
            ME.controls(FORCE, 1),
        ]),
    Scenario::new("excess damage that is prevented still converts its source")
        .interaction(&[FIVE, GIANT, names::SAFE_PASSAGE])
        .permanents(
            P0,
            &[Permanent::new(TYRANT).transformed(), Permanent::new(FIVE)],
        )
        .battlefield(P1, &[GIANT, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[names::SAFE_PASSAGE])
        .actions(&[
            VEHICLE_ATTACKS[0],
            VEHICLE_ATTACKS[1],
            THEM.passes(),
            VEHICLE_ATTACKS[2],
            Resolve,
            ME.yes(),
            ME.targets(GIANT),
            THEM.casts(names::SAFE_PASSAGE),
            Resolve,
            THEM.controls(GIANT, 1),
            THEM.life(20),
            ME.controls(TYRANT, 1),
        ]),
    Scenario::new("a permanent cast this turn converts for no mana when no opponent lost life")
        .battlefield(P0, &[PLAINS, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TYRANT])
        .actions(&[
            ME.casts(TYRANT),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            ME.yes(),
            ME.controls(FORCE, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("mana for the life opponents lost counts life they gained back")
        .interaction(&[BOLT, REVITALIZE])
        .permanents(
            P0,
            &[
                Permanent::new(TYRANT).tapped(),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(REVITALIZE),
            Resolve,
            Resolve,
            THEM.life(20),
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            ME.yes(),
            ME.controls(FORCE, 1),
            ME.mana(ManaColor::Colorless, 3),
        ]),
];

/// "Whenever a player plays a card exiled with" it: the card's owner may play it, a land as a land
/// ([CR 701.18b]), and the ability belongs to the face that says it.
///
/// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
const PLAYED: &[Scenario] = &[
    Scenario::new("an opponent who casts the card exiled from them converts the exiler")
        .interaction(&[GIANT])
        .battlefield(P0, &[STRATEGIST])
        .permanents(
            P1,
            &[
                Permanent::new(GIANT).tapped(),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STRATEGIST),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, GIANT, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(GIANT),
            stack(2),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(PURSUIT, 1),
            Resolve,
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("an opponent who plays the land exiled from them converts the exiler")
        .interaction(&[names::DRYAD_ARBOR])
        .battlefield(P0, &[STRATEGIST])
        .permanents(P1, &[Permanent::new(names::DRYAD_ARBOR).tapped()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STRATEGIST),
            ME.target_count(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.plays(names::DRYAD_ARBOR),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(PURSUIT, 1),
        ]),
    Scenario::new("the second creature to enter in a turn converts the Vehicle that counts them")
        .interaction(&[RAISE])
        .permanents(
            P0,
            &[
                Permanent::new(STRATEGIST).transformed(),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .hand(P0, &[RAISE])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(PURSUIT, 1),
            ME.counters(PURSUIT, CounterKind::PlusOne, 1),
            Resolve,
            ME.controls(STRATEGIST, 1),
            ME.counters(STRATEGIST, CounterKind::PlusOne, 2),
        ]),
];

/// "You may convert Ratchet. When you do, return target artifact card": the reflexive ability is one
/// of the face that has just been turned down, and it triggers only if the permanent converted.
const REFLEXIVE: &[Scenario] = &[
    Scenario::new("a reflexive ability of the face turned down returns a card within the life")
        .interaction(&[REVITALIZE, TWO, FIVE])
        .battlefield(P0, &[MEDIC, PLAINS, PLAINS])
        .hand(P0, &[REVITALIZE])
        .graveyard(P0, &[TWO, FIVE])
        .actions(&[
            ME.casts(REVITALIZE),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(RACER, 1),
            Resolve,
            ME.tapped(TWO, 1),
            ME.has(Zone::Graveyard, FIVE, 1),
        ]),
    Scenario::new("no reflexive ability triggers for a permanent that is not converted")
        .interaction(&[REVITALIZE, TWO])
        .battlefield(P0, &[MEDIC, PLAINS, PLAINS])
        .hand(P0, &[REVITALIZE])
        .graveyard(P0, &[TWO])
        .actions(&[
            ME.casts(REVITALIZE),
            Resolve,
            Resolve,
            ME.no(),
            stack(0),
            ME.controls(MEDIC, 1),
            ME.has(Zone::Graveyard, TWO, 1),
        ]),
    Scenario::new("artifacts put into a graveyard together convert a permanent once")
        .interaction(&[names::MELTDOWN, names::MEMNITE])
        .permanents(
            P0,
            &[
                Permanent::new(MEDIC).transformed(),
                Permanent::new(names::ORNITHOPTER),
                Permanent::new(names::MEMNITE),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[names::MELTDOWN])
        .actions(&[
            ME.casts(names::MELTDOWN),
            Resolve,
            ME.has_cards(Zone::Graveyard, 3),
            stack(1),
            Resolve,
            ME.controls(MEDIC, 1),
        ]),
];

/// "Exile target instant or sorcery card with mana value equal to the damage dealt from their
/// graveyard", which adds up what the tokens dealt to one player, and "Zero is even."
const SPELLS: &[Scenario] = &[
    Scenario::new("tokens that deal two damage copy a spell of mana value two and convert")
        .interaction(&[RAISE, BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(SPY),
                Permanent::token(SOLDIER),
                Permanent::token(SOLDIER),
            ],
        )
        .graveyard(P1, &[RAISE, BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SOLDIER),
            ME.attacks_with(SOLDIER),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(18),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RAISE),
            ME.controls(CAPTAIN, 1),
            Resolve,
            ME.controls(SOLDIER, 4),
            THEM.has(Zone::Exile, RAISE, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("a spell of odd mana value makes one token and one of even mana value the other")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(SPY).transformed(),
                Permanent::token(LASERBEAK),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.controls(SPY, 1),
            ME.controls(RAVAGE, 1),
            ME.controls(LASERBEAK, 1),
        ]),
    Scenario::new("a spell of mana value zero is even")
        .permanents(P0, &[Permanent::new(SPY).transformed()])
        .hand(P0, &[names::ORNITHOPTER])
        .actions(&[
            ME.casts(names::ORNITHOPTER),
            Resolve,
            ME.controls(SPY, 1),
            ME.controls(LASERBEAK, 1),
            ME.controls(RAVAGE, 0),
        ]),
    // "An ability converts its own permanent only if that permanent hasn't converted since the
    // ability was put onto the stack" (see CR 701.28f), so the second makes no token.
    Scenario::new("two spells cast before either ability resolves convert once and make one token")
        .interaction(&[BOLT, RAISE])
        .permanents(
            P0,
            &[
                Permanent::new(SPY).transformed(),
                Permanent::new(MOUNTAIN),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .hand(P0, &[BOLT, RAISE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(RAISE),
            stack(4),
            Resolve,
            ME.controls(SPY, 1),
            ME.controls(LASERBEAK, 1),
            Resolve,
            Resolve,
            ME.controls(SPY, 1),
            ME.controls(RAVAGE, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TORMENTOR, LIFE),
    (TORMENTOR, AT_RANDOM),
    (VETERAN, INTEL),
    (TYRANT, EXCESS),
    (STRATEGIST, PLAYED),
    (MEDIC, REFLEXIVE),
    (SPY, SPELLS),
];
