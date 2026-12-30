//! Triggers on how an ability was activated or aimed, which copy that ability: one that targets
//! only this creature ([CR 115.9c]), copied for each other creature it could target
//! ([CR 707.10d]), and one whose cost sacrificed a permanent ([CR 602.2b]). Beside them, two rules
//! that read a graveyard: encore granted for a card's own mana cost ([CR 702.141a]), and a count
//! of the cards put there from the battlefield this turn.
//!
//! [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
//! [CR 702.141a]: https://yawgatog.com/resources/magic-rules/#R702141a
//! [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AGRUS: &str = names::AGRUS_KOS_ETERNAL_SOLDIER;
const ASHNOD: &str = names::ASHNOD_THE_UNCARING;
const SURGEONS: &str = names::WIRE_SURGEONS;
const HUNTER: &str = names::WRECK_HUNTER;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
/// {T}: target creature gets +2/+2 until end of turn.
const MARSHAL: &str = names::STERN_MARSHAL;
/// {T}: 1 damage to any target.
const TIM: &str = names::PRODIGAL_SORCERER;
/// Shroud.
const ENCHANTRESS: &str = names::ARGOTHIAN_ENCHANTRESS;
/// "Sacrifice this creature: It deals 1 damage to any target."
const FANATIC: &str = names::MOGG_FANATIC;
const TREASURE: &str = "Treasure Token";
const POWERSTONE: &str = "Powerstone Token";
/// Artifact creatures that cost {0} and {U}{1}.
const SPHERE: &str = names::SHIELD_SPHERE;
const GARGOYLE: &str = names::VANTRESS_GARGOYLE;
const BOLT: &str = names::LIGHTNING_BOLT;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const PLUS: CounterKind = CounterKind::PlusOne;

const AIMED: &[Scenario] = &[
    Scenario::new("Agrus Kos copies an ability for each other creature you control")
        .interaction(&[MARSHAL])
        .battlefield(P0, &[AGRUS, MARSHAL, BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(MARSHAL, 0),
            ME.targets(AGRUS),
            stack(2),
            Resolve,
            ME.yes(),
            // The copy for the Bears goes on the stack first and so resolves last.
            ME.picks(BEARS),
            stack(3),
            Resolve,
            ME.pt(MARSHAL, 4, 4),
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.pt(BEARS, 4, 4),
            ME.pt(AGRUS, 3, 4),
            Resolve,
            ME.pt(AGRUS, 5, 6),
            THEM.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Agrus Kos copies nothing when the cost is not paid")
        .interaction(&[MARSHAL])
        .battlefield(P0, &[AGRUS, MARSHAL, BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(MARSHAL, 0),
            ME.targets(AGRUS),
            Resolve,
            ME.no(),
            stack(1),
            Resolve,
            ME.pt(AGRUS, 5, 6),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("an ability that targets another creature does not trigger Agrus Kos")
        .interaction(&[MARSHAL])
        .battlefield(P0, &[AGRUS, MARSHAL, BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(MARSHAL, 0),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.pt(BEARS, 4, 4),
            ME.pt(AGRUS, 3, 4),
        ]),
    Scenario::new("a spell that targets only Agrus Kos does not trigger him")
        .interaction(&[names::BATTLEGROWTH])
        .battlefield(P0, &[AGRUS, BEARS, names::FOREST, PLAINS, PLAINS])
        .hand(P0, &[names::BATTLEGROWTH])
        .actions(&[
            ME.casts(names::BATTLEGROWTH),
            ME.targets(AGRUS),
            stack(1),
            Resolve,
            ME.counters(AGRUS, PLUS, 1),
            ME.counters(BEARS, PLUS, 0),
        ]),
    Scenario::new("an ability that targets another creature too does not trigger Agrus Kos")
        .interaction(&[names::FIRE_SHRINE_KEEPER])
        .battlefield(
            P0,
            &[
                AGRUS,
                BEARS,
                names::FIRE_SHRINE_KEEPER,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(names::FIRE_SHRINE_KEEPER, 0),
            ME.target_count(2),
            ME.targets(AGRUS),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // The ability is an opponent's, but the copies are controlled by the player who paid.
    Scenario::new("Agrus Kos copies an opponent's ability")
        .interaction(&[TIM])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AGRUS, WOLF, BEARS, ORNITHOPTER, PLAINS, PLAINS])
        .battlefield(P1, &[TIM])
        .actions(&[
            THEM.activates(TIM, 0),
            THEM.targets(AGRUS),
            stack(2),
            Resolve,
            ME.yes(),
            ME.picks(WOLF),
            ME.picks(BEARS),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.controls(WOLF, 1),
            ME.controls(AGRUS, 1),
            THEM.controls(TIM, 1),
        ]),
    Scenario::new("Agrus Kos copies a triggered ability, but not for a creature with shroud")
        .interaction(&[names::GUARDIAN_GLADEWALKER, ENCHANTRESS])
        .battlefield(
            P0,
            &[
                AGRUS,
                ENCHANTRESS,
                names::FOREST,
                names::FOREST,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[names::GUARDIAN_GLADEWALKER])
        .actions(&[
            ME.casts(names::GUARDIAN_GLADEWALKER),
            Resolve,
            ME.targets(AGRUS),
            stack(2),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            ME.counters(names::GUARDIAN_GLADEWALKER, PLUS, 1),
            Resolve,
            ME.counters(AGRUS, PLUS, 1),
            ME.counters(ENCHANTRESS, PLUS, 0),
        ]),
    // The ability's source is a spell under it on the stack, which is not what is copied.
    Scenario::new("Agrus Kos copies an ability of a spell still on the stack")
        .interaction(&[names::ELDER_DEEP_FIEND])
        .battlefield(
            P0,
            &[
                AGRUS, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[names::ELDER_DEEP_FIEND])
        .actions(&[
            ME.casts(names::ELDER_DEEP_FIEND),
            ME.target_count(1),
            ME.targets(AGRUS),
            stack(3),
            Resolve,
            ME.yes(),
            stack(3),
            Resolve,
            ME.tapped(BEARS, 1),
            ME.tapped(AGRUS, 0),
            Resolve,
            ME.tapped(AGRUS, 1),
            Resolve,
            ME.controls(names::ELDER_DEEP_FIEND, 1),
        ]),
    Scenario::new("the copies of an ability keep its X")
        .interaction(&[names::KESSIG_WOLF_RUN])
        .battlefield(
            P0,
            &[
                AGRUS,
                BEARS,
                names::KESSIG_WOLF_RUN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                names::FOREST,
                PLAINS,
                PLAINS,
            ],
        )
        .actions(&[
            ME.activates(names::KESSIG_WOLF_RUN, 1),
            ME.x(2),
            ME.targets(AGRUS),
            stack(2),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            ME.pt(BEARS, 4, 2),
            Resolve,
            ME.pt(AGRUS, 5, 4),
        ]),
    // Each copy aims both of the ability's targets at the one creature.
    Scenario::new("an ability that targets Agrus Kos twice is copied")
        .interaction(&[names::DIAOCHAN_ARTFUL_BEAUTY])
        .battlefield(
            P0,
            &[AGRUS, names::DIAOCHAN_ARTFUL_BEAUTY, BEARS, PLAINS, PLAINS],
        )
        .actions(&[
            ME.activates(names::DIAOCHAN_ARTFUL_BEAUTY, 0),
            ME.targets(AGRUS),
            THEM.targets(AGRUS),
            stack(2),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            stack(3),
            Resolve,
            ME.has(Zone::Graveyard, names::DIAOCHAN_ARTFUL_BEAUTY, 1),
            ME.controls(BEARS, 1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(AGRUS, 1),
            Resolve,
            ME.has(Zone::Graveyard, AGRUS, 1),
        ]),
    Scenario::new("Agrus Kos copies an ability whose source was sacrificed for it")
        .interaction(&[FANATIC])
        .battlefield(P0, &[AGRUS, WOLF, FANATIC, PLAINS, PLAINS])
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets(AGRUS),
            ME.has(Zone::Graveyard, FANATIC, 1),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(WOLF, 1),
            ME.controls(AGRUS, 1),
        ]),
];

const SACRIFICED: &[Scenario] = &[
    Scenario::new("Ashnod copies the ability of a creature that sacrificed itself")
        .interaction(&[FANATIC, TIM])
        .battlefield(P0, &[ASHNOD, FANATIC])
        .battlefield(P1, &[TIM])
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            // The copy may have a new target.
            ME.targets(TIM),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, TIM, 1),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Ashnod copies an ability that sacrificed another creature")
        .interaction(&[names::BARRAGE_OGRE, SPHERE])
        .battlefield(P0, &[ASHNOD, names::BARRAGE_OGRE, SPHERE])
        .actions(&[
            ME.activates(names::BARRAGE_OGRE, 0),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Ashnod does not copy an ability with no sacrifice in its cost")
        .interaction(&[TIM])
        .battlefield(P0, &[ASHNOD, TIM])
        .actions(&[
            ME.activates(TIM, 0),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
    // Leonin Scimitar's equip {1} is paid with the Treasure's mana.
    Scenario::new("a Treasure sacrificed for mana does not trigger Ashnod")
        // A token is in a game only through a card that creates it.
        .interaction(&[names::STRIKE_IT_RICH])
        .battlefield(P0, &[ASHNOD, names::LEONIN_SCIMITAR])
        .permanents(P0, &[Permanent::token(TREASURE)])
        .hand(P1, &[names::STRIKE_IT_RICH])
        .actions(&[
            ME.activates(names::LEONIN_SCIMITAR, 1),
            ME.controls(TREASURE, 0),
            stack(1),
            Resolve,
            ME.pt(ASHNOD, 2, 5),
        ]),
    Scenario::new("Ashnod does not copy the ability of a land or an enchantment")
        .interaction(&[names::EVOLVING_WILDS, names::MAKESHIFT_MUNITIONS])
        .battlefield(
            P0,
            &[
                ASHNOD,
                names::EVOLVING_WILDS,
                names::MAKESHIFT_MUNITIONS,
                BEARS,
                MOUNTAIN,
            ],
        )
        .library(P0, &[ISLAND, BEARS])
        .actions(&[
            ME.activates(names::EVOLVING_WILDS, 0),
            stack(1),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.activates(names::MAKESHIFT_MUNITIONS, 0),
            ME.targets_player(THEM),
            ME.picks(BEARS),
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("Ashnod does not copy an opponent's ability")
        .interaction(&[FANATIC])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ASHNOD])
        .battlefield(P1, &[FANATIC])
        .actions(&[
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            stack(1),
            Resolve,
            ME.life(19),
        ]),
];

const ENCORED: &[Scenario] = &[
    Scenario::new("Wire Surgeons gives an artifact creature card encore for its mana cost")
        .interaction(&[GARGOYLE])
        .battlefield(P0, &[SURGEONS, ISLAND, ISLAND])
        .graveyard(P0, &[GARGOYLE])
        .actions(&[
            ME.activates_given(GARGOYLE, 0),
            ME.tapped(ISLAND, 2),
            ME.has(Zone::Exile, GARGOYLE, 1),
            Resolve,
            ME.controls(GARGOYLE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The Gargoyle can't attack, so nothing requires an attack.
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(GARGOYLE, 0),
        ]),
    Scenario::new("a card that costs {0} has encore {0} beside Wire Surgeons")
        .interaction(&[SPHERE])
        .battlefield(P0, &[SURGEONS])
        .graveyard(P0, &[SPHERE])
        .actions(&[
            ME.activates_given(SPHERE, 0),
            Resolve,
            ME.controls(SPHERE, 1),
            ME.has(Zone::Exile, SPHERE, 1),
        ]),
    Scenario::new("only an artifact creature card in your own graveyard has encore")
        .interaction(&[SPHERE, TIM])
        // Prodigal Sorcerer has an ability to activate, so the player is asked for priority.
        .battlefield(P0, &[SURGEONS, TIM, names::FOREST, names::FOREST])
        .graveyard(P0, &[BEARS, names::LEONIN_SCIMITAR])
        .graveyard(P1, &[SPHERE])
        .actions(&[
            ME.can_activate(BEARS, false),
            ME.can_activate(names::LEONIN_SCIMITAR, false),
            ME.can_activate(SPHERE, false),
        ]),
    Scenario::new("encore given by Wire Surgeons makes a token for each opponent")
        .interaction(&[GARGOYLE])
        .seats(3)
        .battlefield(P0, &[SURGEONS, ISLAND, ISLAND])
        .graveyard(P0, &[GARGOYLE])
        .graveyard(P1, &[BEARS; 7])
        .graveyard(P2, &[BEARS; 7])
        .actions(&[
            ME.activates_given(GARGOYLE, 0),
            Resolve,
            ME.controls(GARGOYLE, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GARGOYLE),
            ME.attacks_with(GARGOYLE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            Player(P2).life(15),
        ]),
];

/// Wreck Hunter in hand, with the mana for it and for one red spell.
const WRECKED: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
    .hand(P0, &[HUNTER, BOLT]);
/// Wreck Hunter alone in hand.
const NO_BOLT: Scenario = WRECKED.hand(P0, &[HUNTER]);

const WRECKS: &[Scenario] = &[
    // The Bears died, and the opponent's other cards were there before this turn.
    WRECKED
        .titled("Wreck Hunter counts the cards put into a graveyard from the battlefield")
        .interaction(&[BOLT])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[WOLF, names::LEONIN_SCIMITAR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.controls(POWERSTONE, 1),
            ME.tapped(POWERSTONE, 1),
        ]),
    // Lightning Bolt went to its owner's graveyard from the stack.
    WRECKED
        .titled("a spell that resolved was not put there from the battlefield")
        .interaction(&[BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.controls(POWERSTONE, 0),
        ]),
    NO_BOLT
        .titled("Wreck Hunter does not count a token or a land")
        .interaction(&[
            FANATIC,
            names::EVOLVING_WILDS,
            names::VISCERA_SEER,
            names::RAISE_THE_ALARM,
        ])
        .battlefield(
            P0,
            &[
                names::EVOLVING_WILDS,
                names::VISCERA_SEER,
                FANATIC,
                SWAMP,
                SWAMP,
            ],
        )
        .hand(P1, &[names::RAISE_THE_ALARM])
        .permanents(P0, &[Permanent::token("Soldier Token")])
        .library(P0, &[ISLAND, BEARS])
        .actions(&[
            ME.activates(names::EVOLVING_WILDS, 0),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.activates(names::VISCERA_SEER, 0),
            ME.picks("Soldier Token"),
            Resolve,
            ME.done_picking(),
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.controls(POWERSTONE, 1),
        ]),
    // The creature died under the caster's control but went to its owner's graveyard.
    NO_BOLT
        .titled("Wreck Hunter counts a stolen creature in its owner's graveyard")
        .interaction(&[names::ACT_OF_TREASON, FANATIC])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[HUNTER, names::ACT_OF_TREASON])
        .battlefield(P1, &[FANATIC])
        .actions(&[
            // Mogg Fanatic is the one creature it can target.
            ME.casts(names::ACT_OF_TREASON),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.controls(POWERSTONE, 1),
        ]),
    WRECKED
        .titled("a creature exiled instead of dying is not counted")
        .interaction(&[names::REST_IN_PEACE, BOLT])
        .battlefield(P0, &[names::REST_IN_PEACE, SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.controls(POWERSTONE, 0),
        ]),
    // Back on the battlefield, the card is no longer in the graveyard.
    NO_BOLT
        .titled("a creature card that has left the graveyard is not counted")
        .interaction(&[FANATIC, names::UNEARTH])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, FANATIC])
        .hand(P0, &[HUNTER, names::UNEARTH])
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(names::UNEARTH),
            Resolve,
            ME.controls(FANATIC, 1),
            ME.casts(HUNTER),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.controls(POWERSTONE, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AGRUS, AIMED),
    (ASHNOD, SACRIFICED),
    (SURGEONS, ENCORED),
    (HUNTER, WRECKS),
];
