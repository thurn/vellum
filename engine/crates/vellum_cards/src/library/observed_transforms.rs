//! Permanents seen transforming ([CR 701.27a]) by the abilities around them, and one kept from
//! transforming ([CR 101.2]): Cult of the Waxing Moon, Neglected Heirloom, Vildin-Pack Alpha and
//! Bound by Moonsilver.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const MOONSILVER: &str = names::BOUND_BY_MOONSILVER;
const CULT: &str = names::CULT_OF_THE_WAXING_MOON;
const HEIRLOOM: &str = names::NEGLECTED_HEIRLOOM;
const BLADE: &str = "Ashmouth Blade";
const BANDIT: &str = names::GEIER_REACH_BANDIT;
const ALPHA: &str = "Vildin-Pack Alpha";

/// "{6}: Transform this creature.", an artifact creature on both faces, 4/2 on the back.
const GARGOYLE: &str = names::THRABEN_GARGOYLE;
const ANTAGONIZER: &str = "Stonewing Antagonizer";
/// A Human Werewolf for {R} that transforms by the spells cast last turn.
const MESSENGER: &str = names::VILLAGE_MESSENGER;
const INTRUDER: &str = "Moonrise Intruder";
/// A Human Werewolf with daybound.
const WATCH: &str = names::VILLAGE_WATCH;
const REAVERS: &str = "Village Reavers";
/// A Werewolf with one face.
const ONE_FACED: &str = names::GREATER_WEREWOLF;
const AGGRESSION: &str = names::ACT_OF_AGGRESSION;

const WOLF_TOKEN: &str = "Wolf Token";
const BEARS: &str = props::VANILLA.card;
const BOUNCE: &str = props::REMOVAL.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Bound by Moonsilver is the fourth ability of its text: enchanting, its two bans, then this one.
const MOVE: u8 = 3;

/// "Activated and triggered abilities of the enchanted creature that would cause it to transform
/// can still be activated or triggered." The Gargoyle's controller pays {6} for nothing until the
/// Aura moves to another creature, which its controller does only once each turn and only as a
/// sorcery.
const KEPT_FROM_TRANSFORMING: &[Scenario] = &[
    Scenario::new("a creature bound by Moonsilver pays to transform and does not")
        .interaction(&[GARGOYLE])
        .hand(P0, &[MOONSILVER])
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(
            P1,
            &[GARGOYLE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(MOONSILVER),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(GARGOYLE, 0),
            Resolve,
            THEM.tapped(ISLAND, 6),
            THEM.controls(GARGOYLE, 1),
        ]),
    Scenario::new("Bound by Moonsilver moves once each turn, and what it left transforms")
        .interaction(&[GARGOYLE])
        .hand(P0, &[MOONSILVER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, SWAMP, SWAMP])
        .battlefield(
            P1,
            &[
                GARGOYLE, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(MOONSILVER),
            ME.targets(GARGOYLE),
            Resolve,
            ME.activates(MOONSILVER, MOVE),
            ME.targets(BEARS),
            ME.answers(DecisionKind::ChooseObject, Pick::Card { card: SWAMP }),
            Resolve,
            ME.controls(SWAMP, 1),
            ME.can_activate(MOONSILVER, false),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(GARGOYLE, 0),
            Resolve,
            THEM.controls(ANTAGONIZER, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(MOONSILVER, true),
        ]),
];

/// "A permanent transforms into a non-Human creature if it transforms and is a creature without the
/// creature type Human after transforming, regardless of whether it was a Human creature (or a
/// creature at all) before it transformed."
const INTO_A_NON_HUMAN: &[Scenario] = &[
    Scenario::new("two creatures that transform at once make two Wolves")
        .interaction(&[WATCH])
        .at(1, P0, TurnStep::PostcombatMain)
        .day()
        .battlefield(P0, &[CULT, WATCH, WATCH])
        .library(P1, &[ISLAND])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.controls(REAVERS, 2),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(WOLF_TOKEN, 2),
        ]),
    Scenario::new("a creature that was no Human makes a Wolf as it transforms")
        .interaction(&[GARGOYLE])
        .battlefield(
            P0,
            &[
                CULT, GARGOYLE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            ME.activates(GARGOYLE, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(WOLF_TOKEN, 1),
        ]),
    Scenario::new("a Werewolf that becomes a Human again makes no Wolf")
        .interaction(&[MESSENGER, BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CULT),
                Permanent::new(MESSENGER).transformed(),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT, BOLT])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            stack(0),
            ME.controls(MESSENGER, 1),
            ME.controls(WOLF_TOKEN, 0),
        ]),
    Scenario::new("an opponent's creature that transforms makes no Wolf")
        .interaction(&[GARGOYLE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CULT])
        .battlefield(
            P1,
            &[GARGOYLE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .actions(&[
            THEM.activates(GARGOYLE, 0),
            Resolve,
            stack(0),
            THEM.controls(ANTAGONIZER, 1),
            ME.controls(WOLF_TOKEN, 0),
        ]),
];

const EQUIPPED_GARGOYLE: Scenario = Scenario::setup().interaction(&[GARGOYLE]).battlefield(
    P0,
    &[
        HEIRLOOM, GARGOYLE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
    ],
);

/// "When Neglected Heirloom transforms, it remains attached to the creature it's attached to." It
/// transforms too if it came off that creature while its ability was waiting to resolve.
const EQUIPPED_CREATURE_TRANSFORMS: &[Scenario] = &[
    EQUIPPED_GARGOYLE
        .titled("Neglected Heirloom transforms after what it equips and stays attached")
        .actions(&[
            ME.activates(HEIRLOOM, 2),
            Resolve,
            ME.pt(GARGOYLE, 3, 3),
            ME.activates(GARGOYLE, 0),
            Resolve,
            ME.pt(ANTAGONIZER, 5, 3),
            stack(1),
            Resolve,
            ME.controls(BLADE, 1),
            ME.pt(ANTAGONIZER, 7, 5),
        ]),
    EQUIPPED_GARGOYLE
        .titled("Neglected Heirloom transforms after the creature it equipped has left")
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOUNCE])
        .actions(&[
            ME.activates(HEIRLOOM, 2),
            Resolve,
            ME.activates(GARGOYLE, 0),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(BOUNCE),
            THEM.targets(ANTAGONIZER),
            // Nobody can respond again, so Neglected Heirloom's ability resolves too.
            Resolve,
            ME.controls(ANTAGONIZER, 0),
            ME.controls(BLADE, 1),
        ]),
    Scenario::new("Neglected Heirloom ignores a creature it is not attached to")
        .interaction(&[GARGOYLE])
        .battlefield(
            P0,
            &[
                HEIRLOOM, GARGOYLE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            ME.activates(GARGOYLE, 0),
            Resolve,
            stack(0),
            ME.controls(HEIRLOOM, 1),
        ]),
];

const WITH_AN_ALPHA: Scenario = Scenario::setup()
    .interaction(&[MESSENGER])
    .permanents(
        P0,
        &[
            Permanent::new(BANDIT).transformed(),
            Permanent::new(MOUNTAIN),
        ],
    )
    .hand(P0, &[MESSENGER]);

/// "Whenever a Werewolf you control enters, you may transform it." It is the Werewolf that entered,
/// whoever controls it by then, and nothing is asked of one that has no other face (see
/// [CR 608.2d]): "The player can’t choose an option that’s illegal or impossible".
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
const TRANSFORMS_WHAT_ENTERED: &[Scenario] = &[
    WITH_AN_ALPHA
        .titled("Vildin-Pack Alpha transforms a Werewolf that enters")
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(INTRUDER, 1),
            ME.controls(ALPHA, 1),
        ]),
    WITH_AN_ALPHA
        .titled("Vildin-Pack Alpha may leave a Werewolf as it entered")
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(MESSENGER, 1),
        ]),
    Scenario::new("two Vildin-Pack Alphas transform a Werewolf and transform it back")
        .interaction(&[MESSENGER])
        .permanents(
            P0,
            &[
                Permanent::new(BANDIT).transformed(),
                Permanent::new(BANDIT).transformed(),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[MESSENGER])
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            stack(2),
            Resolve,
            ME.yes(),
            ME.controls(INTRUDER, 1),
            Resolve,
            ME.yes(),
            ME.controls(MESSENGER, 1),
        ]),
    Scenario::new("Vildin-Pack Alpha asks nothing about a Werewolf with one face")
        .interaction(&[ONE_FACED])
        .permanents(
            P0,
            &[
                Permanent::new(BANDIT).transformed(),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[ONE_FACED])
        .actions(&[
            ME.casts(ONE_FACED),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(ONE_FACED, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    WITH_AN_ALPHA
        .titled("Vildin-Pack Alpha transforms the Werewolf an opponent took")
        .interaction(&[MESSENGER, AGGRESSION])
        .at(1, P0, TurnStep::PostcombatMain)
        .library(P1, &[ISLAND])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[AGGRESSION])
        .actions(&[
            ME.casts(MESSENGER),
            Resolve,
            ME.passes(),
            THEM.casts(AGGRESSION),
            PAYS_MANA,
            THEM.targets(MESSENGER),
            Resolve,
            THEM.controls(MESSENGER, 1),
            Resolve,
            ME.yes(),
            // The Werewolf goes back to its owner as the turn ends, on the face it was turned to.
            advance_to(2, TurnStep::Upkeep),
            ME.controls(INTRUDER, 1),
        ]),
];

/// Player 1 pays mana for both Phyrexian symbols of Act of Aggression.
const PAYS_MANA: Action = THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 });

const THREE_PLAYERS: Scenario = POD
    .interaction(&[BOLT, ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(BANDIT).transformed(),
            Permanent::new(MOUNTAIN),
        ],
    )
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
    .library(P2, &[ISLAND]);

/// "To trigger the Werewolf's back face's transform ability, a single player must have cast two or
/// more spells during the previous turn." It may be any player, and each upkeep is any player's.
const SPELLS_OF_ONE_PLAYER: &[Scenario] = &[
    THREE_PLAYERS
        .titled("two spells of one opponent transform the Alpha in another opponent's upkeep")
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.controls(BANDIT, 1),
        ]),
    THREE_PLAYERS
        .titled("one spell of each of two players does not transform the Alpha")
        .hand(P0, &[BOLT])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(37),
            THEM.life(37),
            advance_to(3, TurnStep::Upkeep),
            stack(0),
            ME.controls(ALPHA, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MOONSILVER, KEPT_FROM_TRANSFORMING),
    (CULT, INTO_A_NON_HUMAN),
    (HEIRLOOM, EQUIPPED_CREATURE_TRANSFORMS),
    (BANDIT, TRANSFORMS_WHAT_ENTERED),
    (BANDIT, SPELLS_OF_ONE_PLAYER),
];
