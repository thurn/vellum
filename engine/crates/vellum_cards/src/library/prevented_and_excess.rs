//! Damage prevented to a player ([`vellum_card::TriggerEvent::DamagePreventedTo`], see CR 615.13),
//! the excess of damage that a creature named by an effect deals
//! ([`vellum_card::Amount::ExcessDamage`] after [`vellum_card::DamageInstruction::DealDamageFrom`]), damage
//! dealt by a creature that was dealt damage, and an added combat for goaded attackers.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SQUIRE: &str = names::SELFLESS_SQUIRE;
const CONTEST: &str = names::CONTEST_OF_CLAWS;
const RAPTORS: &str = names::WRATHFUL_RAPTORS;
const BAIT: &str = names::TAKE_THE_BAIT;

/// A 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 3/3.
const CENTAUR: &str = names::CENTAUR_COURSER;
/// A 4/4.
const BALOTH: &str = names::RUMBLING_BALOTH;
/// A 2/1 with deathtouch.
const VIPER: &str = names::AMBUSH_VIPER;
/// A creature with mana value 1.
const ONE: &str = names::RAGING_GOBLIN;
/// A 3/1 Dinosaur.
const COMPANION: &str = names::RAPTOR_COMPANION;
const BOLT: &str = names::LIGHTNING_BOLT;
const FOG: &str = names::FOG;
/// "If a red source would deal damage to you, prevent 2 of that damage."
const SPHERE: &str = names::SPHERE_OF_LAW;
/// "Players can't gain life this turn. Damage can't be prevented this turn. Skullcrack deals 3
/// damage to target player or planeswalker."
const SKULLCRACK: &str = names::SKULLCRACK;
/// "Flame Rift deals 4 damage to each player."
const RIFT: &str = names::FLAME_RIFT;
/// Three loyalty counters.
const WALKER: &str = props::PLANESWALKER.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLUS: CounterKind = CounterKind::PlusOne;

/// P0 casts the Squire, and its first ability resolves.
const SHIELDED: [Action; 3] = [ME.casts(SQUIRE), Resolve, Resolve];

/// The Squire counts what each effect prevents of the damage to its controller, and nothing else.
pub const PREVENTED: &[Scenario] = &[
    // Only its controller is shielded, and from all of the damage this turn.
    Scenario::new("the Squire gets a counter for each damage its own ability prevents")
        .interaction(&[RIFT, BOLT])
        .hand(P0, &[SQUIRE, RIFT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            SHIELDED[0],
            SHIELDED[1],
            SHIELDED[2],
            ME.casts(RIFT),
            Resolve,
            ME.life(20),
            THEM.life(16),
            stack(1),
            Resolve,
            ME.counters(SQUIRE, PLUS, 4),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.counters(SQUIRE, PLUS, 7),
        ]),
    // One effect applies to the damage of both attackers at once, so the ability triggers once.
    Scenario::new("the Squire triggers once for the combat damage that another spell prevents")
        .interaction(&[FOG])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SQUIRE).tapped()])
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[FOG, FOG])
        .battlefield(P1, &[BEARS, CENTAUR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(CENTAUR),
            ME.casts(FOG),
            Resolve,
            advance_to(2, TurnStep::CombatDamage),
            ME.life(20),
            stack(1),
            Resolve,
            stack(0),
            ME.counters(SQUIRE, PLUS, 5),
        ]),
    Scenario::new("the Squire counts only the part of the damage that is prevented")
        .interaction(&[SPHERE, BOLT])
        .battlefield(P0, &[SQUIRE, SPHERE])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
            ME.counters(SQUIRE, PLUS, 2),
        ]),
    Scenario::new("the Squire triggers for each effect that prevents some of the damage")
        .interaction(&[SPHERE, RIFT])
        .battlefield(P0, &[SQUIRE, SPHERE, SPHERE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RIFT])
        .actions(&[
            ME.casts(RIFT),
            Resolve,
            ME.life(20),
            THEM.life(16),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(SQUIRE, PLUS, 4),
        ]),
    Scenario::new("the Squire triggers on nothing where damage can't be prevented")
        .interaction(&[SKULLCRACK])
        .hand(P0, &[SQUIRE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[SKULLCRACK])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            SHIELDED[0],
            SHIELDED[1],
            SHIELDED[2],
            ME.passes(),
            THEM.casts(SKULLCRACK),
            THEM.targets_player(ME),
            ME.life(17),
            stack(0),
            ME.counters(SQUIRE, PLUS, 0),
        ]),
    Scenario::new("the Squire triggers on nothing for damage prevented to another player")
        .interaction(&[SPHERE, RIFT])
        .seats(3)
        .battlefield(P0, &[SQUIRE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RIFT])
        .battlefield(P1, &[SPHERE])
        .actions(&[
            ME.casts(RIFT),
            Resolve,
            ME.life(16),
            THEM.life(18),
            Player(P2).life(16),
            stack(0),
            ME.counters(SQUIRE, PLUS, 0),
        ]),
];

/// P0 casts Contest of Claws. Each player has one creature, so nobody is asked for the targets.
const BITES: [Action; 2] = [ME.casts(CONTEST), Resolve];

/// The value discovered is how far the creature's damage goes past lethal damage.
pub const BITE_EXCESS: &[Scenario] = &[
    Scenario::new("Contest of Claws discovers the excess damage and may cast the card")
        .battlefield(P0, &[BALOTH, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CONTEST])
        .library(P0, &[ISLAND, CENTAUR, BEARS, PLAINS])
        .actions(&[
            BITES[0],
            BITES[1],
            ME.chooses(DecisionKind::CastOffer, BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Contest of Claws puts the discovered card into the hand")
        .battlefield(P0, &[BALOTH, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CONTEST])
        .library(P0, &[ISLAND, CENTAUR, BEARS, PLAINS])
        .actions(&[
            BITES[0],
            BITES[1],
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Contest of Claws discovers nothing for damage that is just lethal")
        .battlefield(P0, &[CENTAUR, FOREST, FOREST])
        .battlefield(P1, &[CENTAUR])
        .hand(P0, &[CONTEST])
        .library(P0, &[ONE, PLAINS])
        .actions(&[
            BITES[0],
            BITES[1],
            THEM.has(Zone::Graveyard, CENTAUR, 1),
            stack(0),
            ME.has(Zone::Hand, ONE, 0),
            ME.library_top(&[ONE, PLAINS]),
        ]),
    Scenario::new("Contest of Claws counts all but 1 of a deathtouch creature's damage")
        .battlefield(P0, &[VIPER, FOREST, FOREST])
        .battlefield(P1, &[BALOTH])
        .hand(P0, &[CONTEST])
        .library(P0, &[BEARS, ONE, PLAINS])
        .actions(&[
            BITES[0],
            BITES[1],
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Hand, ONE, 1),
            THEM.has(Zone::Graveyard, BALOTH, 1),
        ]),
];

/// The Dinosaur that was dealt the damage deals as much, even once it has died.
pub const DINOSAUR_DEALS: &[Scenario] = &[
    Scenario::new("the Raptors deal the damage they are dealt to a player")
        .interaction(&[BOLT])
        .battlefield(P0, &[RAPTORS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(RAPTORS),
            Resolve,
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("another Dinosaur deals the damage that killed it")
        .interaction(&[BOLT, COMPANION])
        .battlefield(P0, &[RAPTORS, COMPANION, MOUNTAIN])
        .battlefield(P1, &[CENTAUR])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(COMPANION),
            Resolve,
            ME.has(Zone::Graveyard, COMPANION, 1),
            ME.targets(CENTAUR),
            Resolve,
            THEM.has(Zone::Graveyard, CENTAUR, 1),
        ]),
    Scenario::new("the Raptors do nothing for a creature that is no Dinosaur of theirs")
        .interaction(&[BOLT])
        .battlefield(P0, &[RAPTORS, BALOTH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[ME.casts(BOLT), ME.targets(BALOTH), Resolve, stack(0)]),
];

/// The attackers untap, attack in the added combat if able, and deal their caster no damage.
pub const BAITED: &[Scenario] = &[
    Scenario::new("the goaded attackers attack again and deal their only opponent no damage")
        .interaction(&[RIFT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 3)],
        )
        .hand(P0, &[BAIT])
        .hand(P1, &[RIFT])
        .battlefield(P1, &[CENTAUR, BEARS, MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(CENTAUR),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.casts(BAIT),
            THEM.tapped(CENTAUR, 0),
            THEM.attacking(CENTAUR, 1),
            advance_to(2, TurnStep::EndOfCombat),
            ME.has_loyalty(WALKER, 3),
            THEM.passes(),
            THEM.attacks_with(CENTAUR),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.tapped(CENTAUR, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.casts(RIFT),
            ME.life(16),
        ]),
    Scenario::new("the goaded attacker attacks a player other than the one who goaded it")
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BAIT])
        .battlefield(P1, &[CENTAUR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(CENTAUR),
            THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            ME.casts(BAIT),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            Player(P2).life(17),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SQUIRE, PREVENTED),
    (CONTEST, BITE_EXCESS),
    (RAPTORS, DINOSAUR_DEALS),
    (BAIT, BAITED),
];
