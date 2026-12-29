//! Who dealt damage and who was dealt it, for the abilities that trigger once for "one or more"
//! sources that damage "one or more" players ([`vellum_card::DamageTaker::PlayersByController`]),
//! and creatures that a goad, a suspicion or a duty counter keeps from attacking or blocking some
//! players ([CR 603.2c], [CR 701.15b], [CR 508.1c], [CR 509.1b]).
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, P3, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BREECHES: &str = names::BREECHES_BRAZEN_PLUNDERER;
const MALCOLM: &str = names::MALCOLM_KEEN_EYED_NAVIGATOR;
const NELLY: &str = names::NELLY_BORCA_IMPULSIVE_ACCUSER;
const PURSUIT: &str = names::HOT_PURSUIT;
const OBLIGATION: &str = names::IMMORTAL_OBLIGATION;
const SLEUTH: &str = names::SERENE_SLEUTH;

/// A Goblin Pirate with "{T}: This creature deals 1 damage to each opponent."
const CREW: &str = names::LIGHTNING_RIG_CREW;
const CLOUD_PIRATES: &str = names::CLOUD_PIRATES;
const BEARS: &str = names::GRIZZLY_BEARS;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
const DECORUM: &str = names::DISRUPT_DECORUM;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const TREASURE: &str = "Treasure Token";
const CLUE: &str = "Clue Token";

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// "Whenever one or more Pirates you control deal damage to your opponents": once for all the
/// damage dealt at one time, with a Treasure for each opponent it was dealt to.
pub const MALCOLM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Malcolm makes one Treasure for two Pirates that hit one opponent")
        .interaction(&[CLOUD_PIRATES])
        .battlefield(P0, &[MALCOLM, CLOUD_PIRATES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MALCOLM),
            ME.attacks_with(CLOUD_PIRATES),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 1),
            THEM.life(17),
        ]),
    Scenario::new("Malcolm makes a Treasure for each opponent that split attacks hit")
        .seats(3)
        .interaction(&[CLOUD_PIRATES])
        .battlefield(P0, &[MALCOLM, CLOUD_PIRATES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MALCOLM),
            attacks(ME, Player(P1)),
            ME.attacks_with(CLOUD_PIRATES),
            attacks(ME, Player(P2)),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 2),
        ]),
    Scenario::new("Malcolm counts noncombat damage a Pirate deals to each opponent")
        .seats(3)
        .interaction(&[CREW])
        .battlefield(P0, &[MALCOLM, CREW])
        .actions(&[
            ME.activates(CREW, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 2),
        ]),
    Scenario::new("Malcolm counts an opponent whom the damage made lose the game")
        .seats(3)
        .life(P1, 1)
        .interaction(&[CREW])
        .battlefield(P0, &[MALCOLM, CREW])
        .actions(&[
            ME.activates(CREW, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 2),
        ]),
    Scenario::new("Malcolm does nothing when the damage of the Pirates is prevented")
        .interaction(&[names::FOG])
        .battlefield(P0, &[MALCOLM, FOREST])
        .hand(P0, &[names::FOG])
        .actions(&[
            ME.casts(names::FOG),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MALCOLM),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            ME.controls(TREASURE, 0),
            THEM.life(20),
        ]),
];

/// "Exile the top card of each of those opponents' libraries. You may play those cards this turn,
/// and you may spend mana as though it were mana of any color to cast those spells."
pub const BREECHES_SCENARIOS: &[Scenario] = &[
    Scenario::new("Breeches lets you play the top card of each opponent a Pirate damaged")
        .seats(3)
        .interaction(&[CREW, names::SHOCK])
        .battlefield(P0, &[BREECHES, CREW])
        .library(P1, &[FOREST, ISLAND])
        .library(P2, &[names::SHOCK, ISLAND])
        .actions(&[
            ME.activates(CREW, 0),
            Resolve,
            stack(1),
            Resolve,
            Player(P1).has(Zone::Exile, FOREST, 1),
            Player(P2).has(Zone::Exile, names::SHOCK, 1),
            ME.plays(FOREST),
            // Shock costs {R}, and the Forest makes {G}.
            ME.casts(names::SHOCK),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(17),
            Player(P2).has(Zone::Graveyard, names::SHOCK, 1),
        ]),
    Scenario::new("Breeches exiles nothing of an opponent no Pirate damaged")
        .seats(3)
        .battlefield(P0, &[BREECHES])
        .library(P1, &[FOREST, ISLAND])
        .library(P2, &[MOUNTAIN, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BREECHES),
            attacks(ME, Player(P2)),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            Player(P1).has_cards(Zone::Exile, 0),
            Player(P2).has(Zone::Exile, MOUNTAIN, 1),
            // Declined: the card stays in exile once the turn is over.
            advance_to(2, TurnStep::Upkeep),
            Player(P2).has(Zone::Exile, MOUNTAIN, 1),
        ]),
];

/// "Whenever one or more creatures an opponent controls deal combat damage to one or more of your
/// opponents, you and the controller of those creatures each draw a card."
pub const NELLY_SCENARIOS: &[Scenario] = &[
    Scenario::new("Nelly Borca draws once for an opponent that hits two others")
        .seats(4)
        .permanents(P0, &[Permanent::new(NELLY).tapped()])
        .battlefield(P1, &[GROUND, FLIER])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[FOREST; 4])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 0),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P1).passes(),
            Player(P1).attacks_with(GROUND),
            attacks(Player(P1), Player(P2)),
            Player(P1).attacks_with(FLIER),
            attacks(Player(P1), Player(P3)),
            advance_to(2, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Player(P1).has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Nelly Borca doesn't draw for a creature that hits her controller")
        .seats(3)
        .permanents(P0, &[Permanent::new(NELLY).tapped()])
        .battlefield(P1, &[FLIER])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[FOREST; 4])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(FLIER),
            attacks(Player(P1), Player(P0)),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 0),
            Player(P1).has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Nelly Borca suspects a creature and goads it at another player")
        .seats(3)
        .battlefield(P0, &[NELLY])
        .battlefield(P1, &[GROUND, FLIER])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[FOREST; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NELLY),
            attacks(ME, Player(P1)),
            ME.targets(GROUND),
            Resolve,
            ME.passes(),
            Player(P1).answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(GROUND),
            Player(P1).answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::DeclareAttackers),
            Player(P1).attacking(GROUND, 1),
            Player(P1).attacking(FLIER, 0),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
];

/// "As long as this enchantment remains on the battlefield, that creature is also goaded", and a
/// turn's control of every goaded or suspected creature once two players have lost.
pub const PURSUIT_SCENARIOS: &[Scenario] = &[
    Scenario::new("Hot Pursuit goads the creature it suspected past its controller's next turn")
        .seats(3)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GROUND])
        .hand(P0, &[PURSUIT])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[FOREST; 4])
        .library(P2, &[ISLAND; 4])
        .actions(&[
            ME.casts(PURSUIT),
            Resolve,
            Resolve,
            // Turn 4 is player 0's next, which would have ended a goad.
            advance_to(5, TurnStep::BeginningOfCombat),
            Player(P2).life(18),
            // It has to attack player 2, so nothing is asked.
            advance_to(5, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P2).life(16),
        ]),
    Scenario::new("Hot Pursuit's creature is goaded no more once the enchantment leaves")
        .seats(3)
        .interaction(&[names::DISENCHANT])
        .battlefield(P0, &[MOUNTAIN, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GROUND])
        .hand(P0, &[PURSUIT, names::DISENCHANT])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(PURSUIT),
            Resolve,
            Resolve,
            ME.casts(names::DISENCHANT),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(GROUND),
            attacks(Player(P1), Player(P0)),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
    Scenario::new("Hot Pursuit takes the goaded creatures once two players have lost")
        .seats(4)
        .life(P2, 1)
        .life(P3, 1)
        .interaction(&[CREW])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, CREW])
        .permanents(P1, &[Permanent::new(GROUND).tapped()])
        .battlefield(P1, &[FLIER])
        .hand(P0, &[PURSUIT])
        .actions(&[
            ME.casts(PURSUIT),
            Resolve,
            ME.targets(GROUND),
            Resolve,
            ME.activates(CREW, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(GROUND, 1),
            ME.tapped(GROUND, 0),
            Player(P1).controls(FLIER, 1),
            // Still goaded, it has to attack player 1 at once.
            advance_to(1, TurnStep::EndOfCombat),
            Player(P1).life(17),
            advance_to(2, TurnStep::Upkeep),
            Player(P1).controls(GROUND, 1),
        ]),
    Scenario::new("Hot Pursuit doesn't trigger at combat while only one player has lost")
        .seats(4)
        .life(P3, 1)
        .interaction(&[CREW])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, CREW])
        .battlefield(P1, &[GROUND])
        .hand(P0, &[PURSUIT])
        .actions(&[
            ME.casts(PURSUIT),
            Resolve,
            Resolve,
            ME.activates(CREW, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            Player(P1).controls(GROUND, 1),
        ]),
];

/// "For as long as that creature has a duty counter on it, it is goaded, can't attack you or a
/// permanent you control, and can't block creatures you control."
pub const OBLIGATION_SCENARIOS: &[Scenario] = &[
    Scenario::new("Immortal Obligation's creature can't attack or block its caster's side")
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanents(P0, &[Permanent::new(GROUND).tapped()])
        .hand(P0, &[OBLIGATION])
        .library(P0, &[PLAINS; 4])
        .graveyard(P1, &[BEARS])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(OBLIGATION),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.counters(BEARS, CounterKind::Duty, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(18),
            THEM.controls(BEARS, 1),
        ]),
    // The Siege is player 0's, and player 1 protects it.
    Scenario::new("Immortal Obligation's creature can't attack a Siege its caster controls")
        .seats(3)
        .interaction(&[SIEGE])
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanents(
            P0,
            &[Permanent::new(SIEGE).counters(CounterKind::Defense, 3)],
        )
        .hand(P0, &[OBLIGATION])
        .graveyard(P2, &[BEARS])
        .library(P1, &[FOREST; 4])
        .library(P2, &[ISLAND; 4])
        .actions(&[
            ME.casts(OBLIGATION),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            // It has to attack, and player 1 is all that is left to attack.
            advance_to(3, TurnStep::PostcombatMain),
            Player(P1).life(18),
            Player(P0).counters(SIEGE, CounterKind::Defense, 3),
        ]),
    Scenario::new("Immortal Obligation ends once its creature has no duty counter")
        .seats(3)
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[PLAINS, PLAINS, HEXMAGE])
        .hand(P0, &[OBLIGATION])
        .graveyard(P1, &[BEARS])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(OBLIGATION),
            Resolve,
            ME.activates(HEXMAGE, 0),
            ME.targets(BEARS),
            Resolve,
            Player(P1).counters(BEARS, CounterKind::Duty, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), Player(P0)),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
    Scenario::new("Immortal Obligation's creature chooses among the others in a six-seat game")
        .seats(6)
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[OBLIGATION])
        .graveyard(P1, &[BEARS])
        .library(P1, &[FOREST; 4])
        .actions(&[
            ME.casts(OBLIGATION),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            // It has to attack, and only whom it attacks is asked.
            Player(P1).deciding(DecisionKind::AttackTarget, 4),
            attacks(Player(P1), Player(P3)),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P3).life(18),
        ]),
];

/// "Investigate for each goaded creature you control. Then each creature you control is no longer
/// goaded."
pub const SLEUTH_SCENARIOS: &[Scenario] = &[
    Scenario::new("Serene Sleuth investigates for each goaded creature, then ends the goads")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[DECORUM])
        .battlefield(P0, &[SLEUTH, GROUND])
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[DECORUM])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            THEM.casts(DECORUM),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(CLUE, 2),
            ME.passes(),
            // Neither has to attack any more: done is offered beside the two creatures.
            ME.deciding(DecisionKind::Attacker, 3),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Serene Sleuth investigates no times with no goaded creature")
        .battlefield(P0, &[SLEUTH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(CLUE, 0),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (MALCOLM, MALCOLM_SCENARIOS),
    (BREECHES, BREECHES_SCENARIOS),
    (NELLY, NELLY_SCENARIOS),
    (PURSUIT, PURSUIT_SCENARIOS),
    (OBLIGATION, OBLIGATION_SCENARIOS),
    (SLEUTH, SLEUTH_SCENARIOS),
];
