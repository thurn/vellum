//! Tokens that one player creates instead of another ([`vellum_card::Rewrite::CreateUnder`]), and
//! damage prevented but for some of it ([`vellum_card::Rewrite::PreventAllBut`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const CUTPURSE: &str = names::CRAFTY_CUTPURSE;
const ALTISAUR: &str = names::TEMPLE_ALTISAUR;

const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
const PROCESSION: &str = names::ANOINTED_PROCESSION;
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const HERO: &str = names::HERO_OF_BLADEHOLD;
const SPECIALIST: &str = names::SLAUGHTER_SPECIALIST;
const HUMAN: &str = "Human Token";
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// You have Crafty Cutpurse and its mana, and the opponent has two copies of Raise the Alarm and
/// their mana, so that the game stops while the first is on the stack.
const fn alarm(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[ALARM])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CUTPURSE])
        .battlefield(P1, &[PLAINS; 4])
        .hand(P1, &[ALARM, ALARM])
}

/// "Each token that would be created under an opponent's control this turn is created under your
/// control instead." ([CR 614.1a]): "Effects that use the word “instead” are replacement
/// effects."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
const TAKEN: &[Scenario] = &[
    alarm("Crafty Cutpurse gives you the tokens an opponent would create").actions(&[
        ME.casts(CUTPURSE),
        Resolve,
        Resolve,
        ME.passes(),
        THEM.casts(ALARM),
        Resolve,
        ME.controls(SOLDIER, 2),
        THEM.controls(SOLDIER, 0),
    ]),
    Scenario::new("Crafty Cutpurse leaves you the tokens you create")
        .interaction(&[ALARM])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[CUTPURSE, ALARM])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
        ]),
    alarm("Crafty Cutpurse's effect outlasts the creature")
        .interaction(&[ALARM, BOLT])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P1, &[ALARM, ALARM, BOLT])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CUTPURSE),
            Resolve,
            ME.has(Zone::Graveyard, CUTPURSE, 1),
            ME.passes(),
            THEM.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
        ]),
    alarm("Crafty Cutpurse's effect ends with the turn")
        .library(P0, &[ISLAND; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ALARM),
            Resolve,
            THEM.controls(SOLDIER, 2),
            ME.controls(SOLDIER, 0),
        ]),
    // Each effect applies once: the tokens go to the other player and back.
    Scenario::new("two opposing Crafty Cutpurses leave the tokens with who would create them")
        .interaction(&[ALARM])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CUTPURSE])
        .battlefield(
            P1,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P1, &[CUTPURSE, ALARM, ALARM])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(ALARM),
            Resolve,
            THEM.controls(SOLDIER, 2),
            ME.controls(SOLDIER, 0),
        ]),
    // "If any of the replacement and/or prevention effects would modify under whose control an
    // object would enter the battlefield, one of them must be chosen" (see CR 616.1b).
    alarm("an opponent's Anointed Procession doesn't double the tokens that become yours")
        .interaction(&[ALARM, PROCESSION])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PROCESSION])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            THEM.controls(SOLDIER, 0),
        ]),
    alarm("your Anointed Procession doubles the tokens that become yours")
        .interaction(&[ALARM, PROCESSION])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, PROCESSION])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 4),
            THEM.controls(SOLDIER, 0),
        ]),
    Scenario::new("Crafty Cutpurse gives you a token that is a copy")
        .interaction(&[COUNTERPART])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CUTPURSE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P1, &[COUNTERPART, COUNTERPART])
        .actions(&[
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERPART),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 1),
        ]),
    // "If an effect would put a creature onto the battlefield attacking under the control of any
    // player except an attacking player, that creature does enter the battlefield, but it's never
    // considered to be an attacking creature" (see CR 506.3b).
    Scenario::new("attacking tokens that become yours are tapped and don't attack you")
        .interaction(&[HERO, BOLT])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CUTPURSE])
        // Something to cast, so the game stops during combat.
        .battlefield(P1, &[HERO, MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.passes(),
            ME.casts(CUTPURSE),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(HERO),
            Action::order_trigger(P1, HERO, 0),
            advance_to(2, TurnStep::DeclareAttackers),
            Resolve,
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.tapped(SOLDIER, 2),
            ME.attacking(SOLDIER, 0),
            THEM.controls(SOLDIER, 0),
        ]),
    // Whoever would create the tokens chooses which effect applies, and each applies once.
    Scenario::new("a player with two opposing Crafty Cutpurses chooses who takes the tokens first")
        .interaction(&[
            ALARM,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[CUTPURSE])
        .battlefield(P2, &[ISLAND; 4])
        .hand(P2, &[CUTPURSE])
        .actions(&[
            Player(P0).passes(),
            Player(P1).casts(CUTPURSE),
            Resolve,
            Resolve,
            Player(P0).passes(),
            Player(P2).casts(CUTPURSE),
            Resolve,
            Resolve,
            Player(P0).casts(ALARM),
            Resolve,
            Player(P0).answers(DecisionKind::ChooseObject, Pick::Player { player: P1 }),
            // The first player's tokens are an opponent's for the second.
            Player(P2).controls(SOLDIER, 2),
            Player(P1).controls(SOLDIER, 0),
            Player(P0).controls(SOLDIER, 0),
        ]),
    Scenario::new("Crafty Cutpurse gives you the tokens that each opponent would create")
        .interaction(&[
            SPECIALIST,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP])
        .hand(P0, &[CUTPURSE, SPECIALIST])
        .actions(&[
            Player(P0).casts(CUTPURSE),
            Resolve,
            Resolve,
            Player(P0).casts(SPECIALIST),
            Resolve,
            Resolve,
            Player(P0).controls(HUMAN, 2),
            Player(P1).controls(HUMAN, 0),
            Player(P2).controls(HUMAN, 0),
        ]),
];

/// A Dinosaur with 3 toughness.
const ARMASAUR: &str = names::STEADFAST_ARMASAUR;
/// A Dinosaur with 1 toughness.
const HATCHLING: &str = names::RAPTOR_HATCHLING;
const DINOSAUR: &str = "Dinosaur Token";
const GIANT: &str = names::HILL_GIANT;
const EARTHQUAKE: &str = names::EARTHQUAKE;
const BALOTH: &str = names::FRENZIED_BALOTH;
const FURNACE: &str = names::FURNACE_OF_RATH;
const PINGER: &str = names::PRODIGAL_PYROMANCER;

/// The opponent has Lightning Bolts and their mana on their turn.
const fn bolts(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT, ARMASAUR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALTISAUR, ARMASAUR])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[BOLT; 3])
}

/// "If a source would deal damage to another Dinosaur you control, prevent all but 1 of that
/// damage." ([CR 615.1a]): "Effects that use the word “prevent” are prevention effects."
///
/// [CR 615.1a]: https://yawgatog.com/resources/magic-rules/#R6151a
const ALL_BUT_ONE: &[Scenario] = &[
    bolts("Temple Altisaur lets each spell deal 1 damage to another Dinosaur").actions(&[
        THEM.casts(BOLT),
        THEM.targets(ARMASAUR),
        Resolve,
        THEM.casts(BOLT),
        THEM.targets(ARMASAUR),
        Resolve,
        ME.controls(ARMASAUR, 1),
        THEM.casts(BOLT),
        THEM.targets(ARMASAUR),
        Resolve,
        ME.controls(ARMASAUR, 0),
    ]),
    bolts("Temple Altisaur doesn't protect itself").actions(&[
        THEM.casts(BOLT),
        THEM.targets(ALTISAUR),
        Resolve,
        ME.controls(ALTISAUR, 1),
        THEM.casts(BOLT),
        THEM.targets(ALTISAUR),
        Resolve,
        ME.controls(ALTISAUR, 0),
    ]),
    bolts("Temple Altisaur protects no creature that isn't a Dinosaur")
        .interaction(&[BOLT])
        .battlefield(P0, &[ALTISAUR, BEARS])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    bolts("the 1 damage Temple Altisaur leaves destroys a Dinosaur with 1 toughness")
        .interaction(&[BOLT, HATCHLING])
        .battlefield(P0, &[ALTISAUR, HATCHLING])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(HATCHLING),
            Resolve,
            Resolve,
            ME.controls(HATCHLING, 0),
            ME.controls(DINOSAUR, 1),
        ]),
    // One of them alone would be destroyed, and the damage never falls below 1.
    Scenario::new("two Temple Altisaurs protect each other from all but 1 damage")
        .interaction(&[EARTHQUAKE, HATCHLING, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ALTISAUR, ARMASAUR, HATCHLING])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[MOUNTAIN; 6])
        .hand(P1, &[EARTHQUAKE])
        .actions(&[
            THEM.casts(EARTHQUAKE),
            THEM.x(5),
            Resolve,
            ME.controls(ALTISAUR, 2),
            ME.controls(ARMASAUR, 1),
            ME.controls(HATCHLING, 0),
            ME.life(15),
        ]),
    // Combat damage is dealt at the same time (see CR 510.2), and each source's is prevented by
    // itself: 2 damage, and then 1 more.
    Scenario::new("two blockers each deal 1 damage to a Dinosaur beside Temple Altisaur")
        .interaction(&[BOLT, GIANT, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ARMASAUR])
        .permanents(
            P1,
            &[
                Permanent::new(GIANT),
                Permanent::new(GIANT),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ARMASAUR),
            ME.done_attacking(),
            THEM.passes(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(ARMASAUR, 1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ARMASAUR),
            Resolve,
            ME.controls(ARMASAUR, 0),
        ]),
    // "If unpreventable damage would be dealt, any applicable prevention effects are still applied
    // to it. Those effects won't prevent any damage" (see CR 615.12).
    Scenario::new("combat damage that can't be prevented is dealt in full beside Temple Altisaur")
        .interaction(&[BALOTH, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ARMASAUR])
        .battlefield(P1, &[BALOTH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ARMASAUR),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BALOTH),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(ARMASAUR, 0),
        ]),
    // The controller of the Dinosaur orders the two (see CR 616.1): doubled first, all but 1 of
    // the 6 damage is prevented. Two such spells leave it alive.
    bolts("Temple Altisaur after Furnace of Rath leaves 1 damage")
        .interaction(&[BOLT, FURNACE, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ARMASAUR, FURNACE])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(ARMASAUR),
            Resolve,
            ME.picks(FURNACE),
            THEM.casts(BOLT),
            THEM.targets(ARMASAUR),
            Resolve,
            ME.picks(FURNACE),
            ME.controls(ARMASAUR, 1),
        ]),
    bolts("Temple Altisaur before Furnace of Rath leaves 2 damage")
        .interaction(&[BOLT, FURNACE, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ARMASAUR, FURNACE])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(ARMASAUR),
            Resolve,
            ME.picks(ALTISAUR),
            THEM.casts(BOLT),
            THEM.targets(ARMASAUR),
            Resolve,
            ME.picks(ALTISAUR),
            ME.controls(ARMASAUR, 0),
        ]),
    // It has none of 1 damage to prevent, so it waits for the 2 that Furnace of Rath makes of it.
    Scenario::new("Temple Altisaur prevents what Furnace of Rath adds to 1 damage unasked")
        .interaction(&[FURNACE, PINGER, ARMASAUR])
        .battlefield(P0, &[ALTISAUR, ARMASAUR, FURNACE, PINGER, PINGER])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets(ARMASAUR),
            Resolve,
            ME.activates(PINGER, 0),
            ME.targets(ARMASAUR),
            Resolve,
            ME.controls(ARMASAUR, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CUTPURSE, TAKEN), (ALTISAUR, ALL_BUT_ONE)];
