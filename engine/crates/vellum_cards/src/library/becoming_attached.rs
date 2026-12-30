//! An Aura or Equipment becoming attached to a permanent, an effect that lasts while it stays
//! attached, and a card that enters attached to a permanent its controller chooses: Eriette, the
//! Beguiler, One Last Job and Magnetic Snuffler. Also an amass that counts what was attached just
//! before it: Shagrat, Loot Bearer. Also an Aura becoming attached to the permanent with the
//! ability, Brood Keeper, and the upkeep of the player who controls what an Aura is attached to,
//! Stab Wound.

use vellum_engine::card::Subtype;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ERIETTE: &str = names::ERIETTE_THE_BEGUILER;
const JOB: &str = names::ONE_LAST_JOB;
const PACIFISM: &str = names::PACIFISM;
const FINESSE: &str = names::AURA_FINESSE;
const RIPPLE: &str = names::REALITY_RIPPLE;
const SASH: &str = names::LION_SASH;
const SHAGRAT: &str = names::SHAGRAT_LOOT_BEARER;
const SNUFFLER: &str = names::MAGNETIC_SNUFFLER;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
/// Mana value 2, as Pacifism's is.
const CHEAP: &str = props::VANILLA.card;
/// Mana value 3.
const DEAR: &str = props::FLIER.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const KEEPER: &str = names::BROOD_KEEPER;
const WOUND: &str = names::STAB_WOUND;
const ANGER: &str = names::BLIND_WITH_ANGER;
const BOLT: &str = names::LIGHTNING_BOLT;
const CONTROL: &str = names::CONTROL_MAGIC;
const DRAGON: &str = "Dragon Token";
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
/// A 6/4, which one Stab Wound leaves alive.
const WURM: &str = names::CRAW_WURM;
/// A 6/6, which two Stab Wounds leave alive.
const DREADMAW: &str = names::COLOSSAL_DREADMAW;

/// "Whenever an Aura you control becomes attached to a nonland permanent an opponent controls with
/// mana value less than or equal to that Aura's mana value, gain control of that permanent for as
/// long as that Aura is attached to it." The Aura entering attached and an effect moving it are
/// both such events ([CR 603.2e]), and the effect ends as the Aura moves, leaves or phases out
/// ([CR 702.26f]), or never begins if it has moved first ([CR 611.2b]).
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
/// [CR 702.26f]: https://yawgatog.com/resources/magic-rules/#R70226f
const WHILE_ATTACHED: &[Scenario] = &[
    Scenario::new("an Aura that enters attached takes a permanent of no greater mana value")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS])
        .battlefield(P1, &[CHEAP])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.controls(CHEAP, 1),
            THEM.controls(CHEAP, 0),
        ]),
    Scenario::new("an Aura takes no permanent of greater mana value")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS])
        .battlefield(P1, &[DEAR])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(DEAR),
            Resolve,
            THEM.controls(DEAR, 1),
        ]),
    Scenario::new("an Aura moved to another permanent gives back the first and takes the second")
        .interaction(&[PACIFISM, FINESSE])
        .hand(P0, &[PACIFISM, FINESSE])
        .library(P0, &[names::ISLAND])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS, names::ISLAND])
        .battlefield(P1, &[CHEAP, props::GREEN_CREATURE.card])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.controls(CHEAP, 1),
            ME.casts(FINESSE),
            ME.targets(props::GREEN_CREATURE.card),
            Resolve,
            Resolve,
            THEM.controls(CHEAP, 1),
            ME.controls(props::GREEN_CREATURE.card, 1),
        ]),
    Scenario::new("an Aura that leaves gives the permanent back")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[CHEAP, names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.controls(CHEAP, 1),
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(PACIFISM),
            THEM.controls(CHEAP, 1),
        ]),
    Scenario::new("an Aura that left before the ability resolves takes nothing")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[CHEAP, names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(PACIFISM),
            THEM.controls(CHEAP, 1),
            ME.has(Zone::Hand, PACIFISM, 1),
        ]),
    Scenario::new("the permanent stays taken once Eriette has left")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[CHEAP, names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(ERIETTE),
            ME.controls(ERIETTE, 0),
            ME.controls(CHEAP, 1),
        ]),
    Scenario::new("an Aura put on a permanent already taken does not hold it")
        .interaction(&[PACIFISM, names::HOLY_STRENGTH])
        .hand(P0, &[PACIFISM, names::HOLY_STRENGTH])
        .battlefield(P0, &[ERIETTE, names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[CHEAP, names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.controls(CHEAP, 1),
            ME.casts(names::HOLY_STRENGTH),
            ME.targets(CHEAP),
            Resolve,
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(PACIFISM),
            THEM.controls(CHEAP, 1),
            THEM.pt(CHEAP, 3, 3),
        ]),
    Scenario::new("a permanent that phases out with its Aura is no longer held")
        .interaction(&[PACIFISM, RIPPLE])
        .hand(P0, &[PACIFISM, RIPPLE])
        .battlefield(
            P0,
            &[
                ERIETTE,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[CHEAP])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            Resolve,
            ME.controls(CHEAP, 1),
            ME.casts(RIPPLE),
            ME.targets(CHEAP),
            Resolve,
            ME.controls(CHEAP, 0),
            THEM.controls(CHEAP, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.controls(CHEAP, 1),
        ]),
];

/// "Return target Aura or Equipment card from your graveyard to the battlefield attached to a
/// creature you control." The creature is chosen as the spell resolves. An Aura that can enchant
/// none of them stays in the graveyard ([CR 303.4i]), and an Equipment enters all the same
/// ([CR 301.5e]). One with reconfigure stops being a creature ([CR 702.151b]).
///
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
/// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
/// [CR 702.151b]: https://yawgatog.com/resources/magic-rules/#R702151b
const ENTERS_ATTACHED: &[Scenario] = &[
    Scenario::new("an Aura from the shared graveyard enters attached")
        .interaction(&[PACIFISM, names::MENTAL_NOTE])
        // Mental Note mills Pacifism into the shared graveyard, where no player owns it.
        .shared_library(&[PACIFISM, names::PLAINS, names::ISLAND])
        .hand(P0, &[names::MENTAL_NOTE, JOB])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                CHEAP,
            ],
        )
        .actions(&[
            ME.casts(names::MENTAL_NOTE),
            ME.casts(JOB),
            Resolve,
            ME.controls(PACIFISM, 1),
        ]),
    Scenario::new("an Equipment enters attached to the creature chosen")
        .hand(P0, &[JOB])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                CHEAP,
                DEAR,
            ],
        )
        .graveyard(P0, &[EQUIPMENT])
        .actions(&[
            ME.casts(JOB),
            Resolve,
            ME.picks(DEAR),
            ME.pt(DEAR, 4, 2),
            ME.pt(CHEAP, 2, 1),
        ]),
    Scenario::new("an Equipment with no creature to go on enters attached to nothing")
        .hand(P0, &[JOB])
        .battlefield(P0, &[names::PLAINS; 4])
        .graveyard(P0, &[EQUIPMENT])
        .actions(&[ME.casts(JOB), Resolve, ME.controls(EQUIPMENT, 1)]),
    Scenario::new("an Aura with no creature to enchant stays in the graveyard")
        .interaction(&[PACIFISM])
        .hand(P0, &[JOB])
        .battlefield(P0, &[names::PLAINS; 4])
        .battlefield(P1, &[CHEAP])
        .graveyard(P0, &[PACIFISM])
        .actions(&[
            ME.casts(JOB),
            Resolve,
            ME.controls(PACIFISM, 0),
            ME.has(Zone::Graveyard, PACIFISM, 1),
        ]),
    Scenario::new("a black Aura enters attached to a creature with no protection from black")
        .interaction(&[names::UNHOLY_STRENGTH, names::WHITE_KNIGHT])
        .hand(P0, &[JOB])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                CHEAP,
                names::WHITE_KNIGHT,
            ],
        )
        .graveyard(P0, &[names::UNHOLY_STRENGTH])
        .actions(&[
            ME.casts(JOB),
            Resolve,
            ME.pt(CHEAP, 4, 2),
            ME.pt(names::WHITE_KNIGHT, 2, 2),
        ]),
    Scenario::new("an Equipment with reconfigure is no creature as it enters attached")
        .interaction(&[SASH])
        .hand(P0, &[JOB])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                CHEAP,
            ],
        )
        .graveyard(P0, &[SASH])
        .actions(&[
            ME.casts(JOB),
            Resolve,
            ME.creature(SASH, false),
            ME.has_subtype(SASH, Subtype::Equipment, true),
        ]),
    Scenario::new("a creature the first mode returns can wear the Equipment the third returns")
        .hand(P0, &[JOB])
        .battlefield(P0, &[names::PLAINS; 6])
        .graveyard(P0, &[CHEAP, EQUIPMENT])
        .actions(&[
            ME.casts(JOB),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            Resolve,
            ME.pt(CHEAP, 3, 2),
        ]),
];

/// "Return target Equipment card from your graveyard to the battlefield attached to this
/// creature." The creature is the only host, so no one is asked. If it has left, the Equipment
/// still returns, attached to nothing ([CR 301.5e]).
///
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
const ATTACHED_TO_THIS: &[Scenario] = &[
    Scenario::new("the returned Equipment is attached to the creature that returned it")
        .hand(P0, &[SNUFFLER])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                CHEAP,
            ],
        )
        .graveyard(P0, &[EQUIPMENT])
        .actions(&[
            ME.casts(SNUFFLER),
            Resolve,
            Resolve,
            ME.pt(SNUFFLER, 5, 5),
            ME.pt(CHEAP, 2, 1),
        ]),
    Scenario::new("the Equipment returns unattached once that creature has left")
        .interaction(&[SWORDS])
        .hand(P0, &[SNUFFLER, SWORDS])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                CHEAP,
            ],
        )
        .graveyard(P0, &[EQUIPMENT])
        .actions(&[
            ME.casts(SNUFFLER),
            Resolve,
            ME.casts(SWORDS),
            ME.targets(SNUFFLER),
            Resolve,
            Resolve,
            ME.controls(EQUIPMENT, 1),
            ME.pt(CHEAP, 2, 1),
        ]),
];

/// "Attach up to one target Equipment to it. Then amass Orcs X, where X is the number of Equipment
/// attached to" it. The instructions are followed in order ([CR 608.2c]), so the Equipment
/// attached by the first is counted by the second.
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
const COUNTED_AFTER_ATTACHING: &[Scenario] =
    &[
        Scenario::new("an Equipment attached as it attacks is counted for the amass that follows")
            .battlefield(P0, &[SHAGRAT, EQUIPMENT])
            .actions(&[
                ME.attacks_with(SHAGRAT),
                ME.target_count(1),
                Resolve,
                ME.pt(SHAGRAT, 5, 5),
                ME.token_pt("Orc Army Token", 1, 1),
            ]),
    ];

/// "Whenever an Aura becomes attached to this creature": any player's Aura that enters attached to
/// it or moves onto it from another permanent, and never one that stays where it is ([CR 603.2e]).
/// The Dragon is made by whoever controls the creature once the Aura is on it.
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
const ONTO_THIS: &[Scenario] = &[
    Scenario::new("each Aura that enters attached to Brood Keeper makes a Dragon")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM, PACIFISM])
        .battlefield(P0, &[KEEPER, PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(PACIFISM),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.token_pt(DRAGON, 2, 2),
            ME.casts(PACIFISM),
            ME.targets(KEEPER),
            Resolve,
            Resolve,
            ME.controls(DRAGON, 2),
        ]),
    Scenario::new("the Dragon that Brood Keeper made grows twice until end of turn")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        // Pacifism's generic mana may tap a Mountain, and two must stay for the Dragon.
        .battlefield(P0, &[KEEPER, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(PACIFISM),
            Resolve,
            Resolve,
            ME.activates(DRAGON, 0),
            Resolve,
            ME.token_pt(DRAGON, 3, 2),
            ME.activates(DRAGON, 0),
            Resolve,
            ME.token_pt(DRAGON, 4, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.token_pt(DRAGON, 2, 2),
        ]),
    Scenario::new("an Aura on another creature or an Equipment on Brood Keeper makes no Dragon")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(
            P0,
            &[
                KEEPER, CHEAP, EQUIPMENT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            stack(0),
            ME.activates(EQUIPMENT, 1),
            ME.targets(KEEPER),
            Resolve,
            stack(0),
            ME.controls(DRAGON, 0),
        ]),
    Scenario::new("an Aura moved onto Brood Keeper makes a Dragon and one that stays makes none")
        .interaction(&[PACIFISM, FINESSE])
        .hand(P0, &[PACIFISM, FINESSE, FINESSE])
        .library(P0, &[ISLAND, ISLAND])
        // Pacifism's generic mana may tap an Island, and two must stay for the Finesses.
        .battlefield(P0, &[KEEPER, CHEAP, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(PACIFISM),
            ME.targets(CHEAP),
            Resolve,
            ME.controls(DRAGON, 0),
            ME.casts(FINESSE),
            ME.targets(KEEPER),
            Resolve,
            Resolve,
            ME.controls(DRAGON, 1),
            ME.casts(FINESSE),
            ME.targets(KEEPER),
            Resolve,
            stack(0),
            ME.controls(DRAGON, 1),
        ]),
    Scenario::new("an opponent's Aura on Brood Keeper makes its controller a Dragon")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[KEEPER])
        .actions(&[
            ME.casts(PACIFISM),
            Resolve,
            Resolve,
            THEM.controls(DRAGON, 1),
            ME.controls(DRAGON, 0),
        ]),
    Scenario::new("an Aura on one Brood Keeper of two makes one Dragon")
        .interaction(&[PACIFISM])
        .hand(P0, &[PACIFISM])
        .battlefield(P0, &[KEEPER, KEEPER, PLAINS, PLAINS])
        .actions(&[
            ME.casts(PACIFISM),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    Scenario::new("an Aura that takes Brood Keeper makes the Dragon for its new controller")
        .interaction(&[CONTROL])
        .hand(P0, &[CONTROL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[KEEPER])
        .actions(&[
            ME.casts(CONTROL),
            Resolve,
            Resolve,
            ME.controls(KEEPER, 1),
            ME.controls(DRAGON, 1),
            THEM.controls(DRAGON, 0),
        ]),
];

/// "At the beginning of the upkeep of enchanted creature's controller, that player loses 2 life."
/// The ability triggers for the player who controls the creature as the step begins
/// ([CR 303.4e]), and that player loses the life whatever happens to the Aura or to the creature
/// before it resolves.
///
/// [CR 303.4e]: https://yawgatog.com/resources/magic-rules/#R3034e
const UPKEEP_OF_THE_HOSTS_CONTROLLER: &[Scenario] = &[
    Scenario::new(
        "Stab Wound costs the enchanted creature's controller life in their upkeep alone",
    )
    .hand(P0, &[WOUND])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[WURM])
    .actions(&[
        ME.casts(WOUND),
        Resolve,
        THEM.pt(WURM, 4, 2),
        advance_to(2, TurnStep::Upkeep),
        stack(1),
        Resolve,
        THEM.life(18),
        ME.life(20),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(3, TurnStep::Upkeep),
        stack(0),
        THEM.life(18),
        ME.life(20),
    ]),
    Scenario::new("Stab Wound on a stolen creature costs the player who took it life")
        .interaction(&[CONTROL])
        .hand(P0, &[WOUND, CONTROL])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[WURM])
        .actions(&[
            ME.casts(WOUND),
            Resolve,
            ME.casts(CONTROL),
            Resolve,
            ME.controls(WURM, 1),
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.life(18),
            THEM.life(20),
        ]),
    Scenario::new("two Stab Wounds on one creature each cost its controller life")
        .hand(P0, &[WOUND, WOUND])
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[DREADMAW])
        .actions(&[
            ME.casts(WOUND),
            Resolve,
            ME.casts(WOUND),
            Resolve,
            THEM.pt(DREADMAW, 2, 2),
            advance_to(2, TurnStep::Upkeep),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Stab Wound returned to hand in response still costs that player life")
        .hand(P0, &[WOUND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[WURM, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(WOUND),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.casts(props::REMOVAL.card),
            Resolve,
            ME.has(Zone::Hand, WOUND, 1),
            stack(1),
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new(
        "a creature stolen in response leaves the life loss with the player it began with",
    )
    .interaction(&[ANGER, BOLT])
    .hand(P0, &[WOUND, ANGER, BOLT])
    .battlefield(
        P0,
        &[
            SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .battlefield(P1, &[WURM])
    .actions(&[
        ME.casts(WOUND),
        Resolve,
        advance_to(2, TurnStep::Upkeep),
        THEM.passes(),
        // Holding a Bolt, the caster is asked for priority again, so nothing resolves yet.
        ME.casts(ANGER),
        stack(2),
        Resolve,
        ME.controls(WURM, 1),
        stack(1),
        THEM.life(20),
        Resolve,
        THEM.life(18),
        ME.life(20),
    ]),
    Scenario::new("Stab Wound among three players waits for the enchanted creature's controller")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[CHEAP])
        .command_zone(P1, &[CHEAP])
        .command_zone(P2, &[CHEAP])
        .hand(P0, &[WOUND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P2, &[WURM])
        .actions(&[
            Player(P0).casts(WOUND),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Player(P0).life(40),
            Player(P1).life(40),
            Player(P2).life(38),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ERIETTE, WHILE_ATTACHED),
    (JOB, ENTERS_ATTACHED),
    (SNUFFLER, ATTACHED_TO_THIS),
    (SHAGRAT, COUNTED_AFTER_ATTACHING),
    (KEEPER, ONTO_THIS),
    (WOUND, UPKEEP_OF_THE_HOSTS_CONTROLLER),
];
