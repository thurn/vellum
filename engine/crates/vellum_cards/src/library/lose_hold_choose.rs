//! What players lose, hold and choose: a hand size counted from a graveyard, no loss for having
//! no life, an offer to each opponent with a consequence for those who refused, a permission that
//! a creature's death opens, copies until the next end step, and copies of several cards cast one
//! after another.

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props};

const WINTER: &str = names::WINTER_MISANTHROPIC_GUIDE;
const GRIMOIRE: &str = names::MARINA_VENDRELLS_GRIMOIRE;
const STICKTWISTER: &str = names::OSSEOUS_STICKTWISTER;
const ZOYOWA: &str = names::ZOYOWA_LAVA_TONGUE;
const SPRINTER: &str = names::UNDEAD_SPRINTER;
const NIKO: &str = names::NIKO_LIGHT_OF_HOPE;
const TALE: &str = names::THE_TALE_OF_TAMIYO;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const NATURALIZE: &str = names::NATURALIZE;
const SHOCK: &str = names::SHOCK;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const CORPSE: &str = names::WALKING_CORPSE;
const SHARD: &str = "Shard Token";

/// Four card types: land, artifact, creature and instant.
const FOUR_TYPES: &[&str] = &[names::FOREST, THOPTER, BOLT];

/// "Each opponent's maximum hand size is equal to seven minus the number of those card types",
/// those of your graveyard, read in the opponent's cleanup step ([CR 514.1]): "they discard enough
/// cards to reduce their hand size to that number."
///
/// [CR 514.1]: https://yawgatog.com/resources/magic-rules/#R5141
const WINTER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Winter leaves an opponent three cards with four card types in your graveyard")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[WINTER])
        .graveyard(P0, FOUR_TYPES)
        .hand(P1, &[names::ISLAND; 5])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            THEM.has_cards(Zone::Hand, 3),
            THEM.has_cards(Zone::Graveyard, 2),
        ]),
    Scenario::new("Winter leaves the hand sizes alone with three card types")
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[WINTER])
        .graveyard(P0, &[names::FOREST, THOPTER])
        .hand(P1, &[names::ISLAND; 5])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            THEM.has_cards(Zone::Hand, 5),
        ]),
];

/// "You ... don't lose the game for having 0 or less life", which is one state-based action
/// ([CR 704.5a]) and no more: "If a player has 0 or less life, that player loses the game."
///
/// [CR 704.5a]: https://yawgatog.com/resources/magic-rules/#R7045a
const GRIMOIRE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Marina Vendrell's Grimoire keeps a player below 0 life who has a card left")
        .interaction(&[BOLT])
        .life(P0, 2)
        .battlefield(P0, &[GRIMOIRE, names::MOUNTAIN])
        .hand(
            P0,
            &[
                BOLT,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(-1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Marina Vendrell's Grimoire makes a player with no cards left lose")
        .interaction(&[BOLT])
        .battlefield(P0, &[GRIMOIRE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            wins(THEM),
        ]),
    Scenario::new("A player at 0 or less life loses as Marina Vendrell's Grimoire leaves")
        .interaction(&[NATURALIZE, SHOCK])
        .life(P0, 2)
        .battlefield(
            P0,
            &[GRIMOIRE, names::MOUNTAIN, names::FOREST, names::FOREST],
        )
        .hand(P0, &[NATURALIZE, SHOCK, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(names::ISLAND),
            ME.picks(names::ISLAND),
            ME.life(0),
            ME.casts(NATURALIZE),
            // Its one target is chosen without a question.
            Resolve,
            wins(THEM),
        ]),
];

/// "Each opponent may sacrifice a nonland permanent of their choice or discard a card. Then this
/// creature deals damage equal to its power to each opponent who didn't": all decide, then all act
/// ([CR 101.4]): "Then the actions happen simultaneously."
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
const STICKTWISTER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Osseous Sticktwister hits an opponent who gives nothing up")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STICKTWISTER])
        .graveyard(P0, FOUR_TYPES)
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.done_picking(),
            THEM.controls(BEARS, 1),
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Osseous Sticktwister spares an opponent who discards a card")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STICKTWISTER])
        .graveyard(P0, FOUR_TYPES)
        .battlefield(P1, &[BEARS])
        .hand(P1, &[names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.picks_up_to(names::ISLAND),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            THEM.controls(BEARS, 1),
            THEM.life(20),
            ME.life(20),
        ]),
    Scenario::new("Osseous Sticktwister hits an opponent who has nothing to give up")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STICKTWISTER])
        .graveyard(P0, FOUR_TYPES)
        .battlefield(P1, &[names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Two opponents choose for Osseous Sticktwister before either sacrifices")
        .seats(3)
        .format(GameFormat::Commander)
        .interaction(&[
            BOLT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STICKTWISTER])
        .graveyard(P0, FOUR_TYPES)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[CORPSE])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            Player(P1).picks_up_to(BEARS),
            Player(P1).controls(BEARS, 1),
            Player(P2).done_picking(),
            Player(P1).has(Zone::Graveyard, BEARS, 1),
            Player(P2).controls(CORPSE, 1),
            Player(P1).life(40),
            Player(P2).life(38),
            Player(P0).life(42),
        ]),
];

/// Zoyowa with a creature to kill for its controller to descend this turn.
const fn zoyowa(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[SHOCK])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[ZOYOWA, BEARS, names::MOUNTAIN])
        .hand(P0, &[SHOCK])
}

/// "If you descended this turn, each opponent may discard a card or sacrifice a permanent of
/// their choice. Zoyowa deals 3 damage to each opponent who didn't."
const ZOYOWA_SCENARIOS: &[Scenario] = &[
    zoyowa("Zoyowa damages an opponent who gives nothing up")
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.done_picking(),
            THEM.controls(names::ISLAND, 1),
            THEM.has(Zone::Hand, names::FOREST, 1),
            THEM.life(17),
            ME.life(20),
        ]),
    zoyowa("Zoyowa spares an opponent who sacrifices a land")
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.picks_up_to(names::ISLAND),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            THEM.has(Zone::Hand, names::FOREST, 1),
            THEM.life(20),
        ]),
    zoyowa("Zoyowa spares an opponent who discards a card")
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.picks_up_to(names::FOREST),
            THEM.has(Zone::Graveyard, names::FOREST, 1),
            THEM.controls(names::ISLAND, 1),
            THEM.life(20),
        ]),
    zoyowa("Zoyowa damages an opponent who has nothing to give up").actions(&[
        ME.casts(SHOCK),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::End),
        Resolve,
        THEM.life(17),
    ]),
    zoyowa("Zoyowa's ability doesn't trigger in a turn without a descent")
        .battlefield(P1, &[names::ISLAND])
        .actions(&[
            // An instant card is no permanent card.
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.life(18),
        ]),
    zoyowa("Two opponents choose for Zoyowa before either gives anything up")
        .seats(3)
        .format(GameFormat::Commander)
        .interaction(&[
            SHOCK,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P1, &[names::ISLAND])
        .battlefield(P2, &[names::FOREST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            Player(P1).picks_up_to(names::ISLAND),
            Player(P1).controls(names::ISLAND, 1),
            Player(P2).done_picking(),
            Player(P1).controls(names::ISLAND, 0),
            Player(P2).controls(names::FOREST, 1),
            Player(P1).life(40),
            Player(P2).life(37),
            Player(P0).life(40),
        ]),
];

/// The cast of Undead Sprinter by its own permission.
const FROM_GRAVEYARD: Action = Action::Cast {
    player: P0,
    card: SPRINTER,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// "You may cast this card from your graveyard if a non-Zombie creature died this turn. If you
/// do, this creature enters with a +1/+1 counter on it."
const SPRINTER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Undead Sprinter is cast from the graveyard after an opponent's creature died")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::SWAMP])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[SPRINTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            FROM_GRAVEYARD,
            Resolve,
            ME.counters(SPRINTER, CounterKind::PlusOne, 1),
            ME.pt(SPRINTER, 3, 3),
        ]),
    Scenario::new("Undead Sprinter cast from the hand gets no counter")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::SWAMP])
        .hand(P0, &[BOLT, SPRINTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(SPRINTER),
            Resolve,
            ME.pt(SPRINTER, 2, 2),
        ]),
];

/// "Shards you control become copies of it until the next end step. Return it to the battlefield
/// ... at the beginning of the next end step."
const NIKO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Niko's Shards are the exiled creature until the next end step")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                BEARS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[NIKO])
        // Cards that neither player can cast or play.
        .library(P0, &[CORPSE; 6])
        .library(P1, &[CORPSE; 6])
        .actions(&[
            ME.casts(NIKO),
            Resolve,
            Resolve,
            ME.controls(SHARD, 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            // Niko is legendary, so the one target is chosen without a question.
            ME.activates(NIKO, 1),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(BEARS, 2),
            ME.controls(SHARD, 0),
            advance_to(3, TurnStep::End),
            // The copies ended as the step began, and the ability that returns it is waiting.
            ME.controls(SHARD, 2),
            ME.controls(BEARS, 0),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(SHARD, 2),
        ]),
    Scenario::new("Niko's Shards last through the end step they became copies in")
        .at(1, P0, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(NIKO),
                Permanent::new(BEARS),
                Permanent::token(SHARD),
            ],
        )
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            // Niko is legendary, so the one target is chosen without a question.
            ME.activates(NIKO, 1),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(BEARS, 1),
            ME.controls(SHARD, 0),
            advance_to(2, TurnStep::End),
            ME.controls(SHARD, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// "If two cards that share a card type were milled this way, draw a card and repeat this
/// process", and "Copy them. You may cast any number of the copies", which are paid for.
const TALE_SCENARIOS: &[Scenario] = &[
    Scenario::new("The Tale of Tamiyo mills until the two cards share no card type")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[TALE])
        .library(
            P0,
            &[
                // An artifact creature and a creature share a type; a land and an instant don't.
                THOPTER,
                BEARS,
                names::ISLAND,
                names::FOREST,
                BOLT,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(TALE),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Graveyard, 4),
            ME.has(Zone::Hand, names::ISLAND, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("The Tale of Tamiyo's copies are cast one after another in any order")
        .interaction(&[BOLT, DIVINATION])
        .at(3, P0, TurnStep::Draw)
        .permanents(
            P0,
            &[
                Permanent::new(TALE).counters(CounterKind::Lore, 3),
                // Enough for Bolt, whichever lands pay the generic mana of Divination.
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .graveyard(P0, &[BOLT, DIVINATION])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.target_count(2),
            ME.targets(BOLT),
            // Two targets of two cards: the second is chosen without a question.
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, DIVINATION, 1),
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            // XMage asks about each copy in its own order, so nothing is said between the two.
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, DIVINATION, 1),
        ]),
    Scenario::new("The Tale of Tamiyo's player may cast only one of the copies")
        .interaction(&[BOLT, DIVINATION])
        .at(3, P0, TurnStep::Draw)
        .permanents(
            P0,
            &[
                Permanent::new(TALE).counters(CounterKind::Lore, 3),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .graveyard(P0, &[BOLT, DIVINATION])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.target_count(2),
            ME.targets(BOLT),
            // Two targets of two cards: the second is chosen without a question.
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            Resolve,
            THEM.life(17),
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Exile, DIVINATION, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WINTER, WINTER_SCENARIOS),
    (GRIMOIRE, GRIMOIRE_SCENARIOS),
    (STICKTWISTER, STICKTWISTER_SCENARIOS),
    (ZOYOWA, ZOYOWA_SCENARIOS),
    (SPRINTER, SPRINTER_SCENARIOS),
    (NIKO, NIKO_SCENARIOS),
    (TALE, TALE_SCENARIOS),
];
