//! Combats that remember the one before, and attackers told apart by the player they attack: an
//! opponent chosen at random "that this creature didn't attack during your last combat"
//! ([`vellum_card::ChoiceEffect::OpponentAtRandom`]), "whenever enchanted player is attacked"
//! ([`vellum_card::Trigger::enchanted_player_is_attacked`]), "whenever you attack with this
//! creature and/or your commander" ([`vellum_card::Trigger::attack_with_this_or`]), and creatures
//! attacking "that player" or "the player with the most life"
//! ([`vellum_card::Filter::AttackingPlayer`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::attacks;
use crate::{names, props};

pub(super) const HELLKITE: &str = names::TERRITORIAL_HELLKITE;
pub(super) const CURSE: &str = names::CURSE_OF_OPULENCE;
pub(super) const RANGE: &str = names::WITHIN_RANGE;
pub(super) const SCOURGE: &str = names::SCOURGE_OF_THE_THRONE;
pub(super) const LEADER: &str = names::AINOK_STRIKE_LEADER;
pub(super) const GORNOG: &str = names::GORNOG_THE_RED_REAPER;

/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const BOLT: &str = names::LIGHTNING_BOLT;
const DISENCHANT: &str = names::DISENCHANT;
const MURDER: &str = names::MURDER;
/// A 5/5 Warrior.
const INTIMIDATOR: &str = names::BOLDWYR_INTIMIDATOR;
const GOLD: &str = "Gold Token";
const GOBLIN: &str = "Goblin Token";

/// A 2/1, a 2/2 and a 3/3.
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const ISLANDS: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND];

const THIRD: Player = Player(P2);

/// With one opponent the choice is that player, then nobody, then that player again: in the
/// combat before the third the Dragon attacked nobody.
pub(super) const EVERY_OTHER_COMBAT: &[Scenario] = &[
    Scenario::new("Territorial Hellkite attacks its one opponent every other combat")
        .battlefield(P0, &[HELLKITE])
        .library(P0, ISLANDS)
        .library(P1, ISLANDS)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // It must attack, so nothing asks its controller what attacks.
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.tapped(HELLKITE, 0),
            Resolve,
            ME.tapped(HELLKITE, 1),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(14),
            advance_to(5, TurnStep::BeginningOfCombat),
            Resolve,
            advance_to(5, TurnStep::PostcombatMain),
            THEM.life(8),
        ]),
    // The last combat is the one before this one, though it was in the same turn.
    Scenario::new("Territorial Hellkite can't choose whom it attacked earlier in the turn")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[HELLKITE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // It must attack, so nothing asks its controller what attacks.
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.casts(ASSAULT),
            Resolve,
            ME.tapped(HELLKITE, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.tapped(HELLKITE, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    // Whichever opponent is chosen first, the other is the only one left the next time.
    Scenario::new("Territorial Hellkite attacks each of two opponents in turn")
        .seats(3)
        .battlefield(P0, &[HELLKITE])
        .library(P0, ISLANDS)
        .library(P1, ISLANDS)
        .library(P2, ISLANDS)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            // It must attack, so nothing asks its controller what attacks.
            Resolve,
            advance_to(4, TurnStep::BeginningOfCombat),
            Resolve,
            advance_to(4, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(14),
            THIRD.life(14),
        ]),
];

/// Each player whose creatures attack enchanted player makes one Gold, and so does the Aura's
/// controller, whoever attacks.
pub(super) const ENCHANTED_PLAYER_ATTACKED: &[Scenario] = &[
    Scenario::new("Curse of Opulence makes one Gold for its controller's own attack")
        .battlefield(P0, &[ELK, BEARS, MOUNTAIN])
        .hand(P0, &[CURSE])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            ME.controls(GOLD, 1),
            THEM.controls(GOLD, 0),
        ]),
    Scenario::new("Curse of Opulence pays an opponent who attacks the enchanted player")
        .seats(3)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[CURSE])
        .battlefield(P1, &[ELK, BEARS])
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THIRD),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ELK),
            attacks(THEM, THIRD),
            THEM.attacks_with(BEARS),
            attacks(THEM, THIRD),
            stack(1),
            Resolve,
            ME.controls(GOLD, 1),
            THEM.controls(GOLD, 1),
            THIRD.controls(GOLD, 0),
        ]),
    // Player 0 is attacked, and the Curse enchants player 2.
    Scenario::new("Curse of Opulence ignores an attack on another player")
        .seats(3)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[CURSE])
        .battlefield(P1, &[ELK])
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THIRD),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ELK),
            attacks(THEM, ME),
            stack(0),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            ME.controls(GOLD, 0),
        ]),
    Scenario::new("Curse of Opulence ignores an attack on the enchanted player's planeswalker")
        .battlefield(P0, &[ELK, MOUNTAIN])
        .hand(P0, &[CURSE])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GOLD, 0),
        ]),
    // "If no creatures are attacking the enchanted player as a Curse's ability resolves ..., only
    // the Curse's controller performs its actions."
    Scenario::new("An opponent whose attacker has died makes no Gold")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[CURSE, BOLT])
        .battlefield(P1, &[ELK])
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(ELK),
            stack(1),
            ME.casts(BOLT),
            ME.targets(ELK),
            // The Curse's ability follows, with nothing left for anyone to do first.
            Resolve,
            ME.controls(GOLD, 1),
            THEM.controls(GOLD, 0),
        ]),
    // The Aura has left, and "that player" is still the player who was attacked.
    Scenario::new("The attacker makes a Gold though the Curse has left")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[CURSE])
        .battlefield(P1, &[ELK, PLAINS, SWAMP, SWAMP])
        .hand(P1, &[DISENCHANT])
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ELK),
            stack(1),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.controls(CURSE, 0),
            Resolve,
            ME.controls(GOLD, 1),
            THEM.controls(GOLD, 1),
        ]),
];

/// Each opponent loses life for their own attackers alone, and none for a planeswalker's.
pub(super) const EACH_FOR_THEIR_ATTACKERS: &[Scenario] = &[
    Scenario::new("Within Range counts the attackers of each opponent apart")
        .seats(3)
        .battlefield(P0, &[RANGE, ELK, BEARS, WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            attacks(ME, THEM),
            ME.attacks_with(BEARS),
            attacks(ME, THEM),
            ME.attacks_with(WOLF),
            attacks(ME, THIRD),
            stack(1),
            Resolve,
            ME.life(20),
            THEM.life(18),
            THIRD.life(19),
        ]),
    Scenario::new("Within Range doesn't count a creature attacking a planeswalker")
        .battlefield(P0, &[RANGE, ELK, BEARS])
        .battlefield(P1, &[WALKER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.attacks_with(BEARS),
            ME.answers(
                DecisionKind::AttackTarget,
                vellum_scenario::Pick::DefendingPlayer,
            ),
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
];

/// Dethrone and the untap are asked apart, and only the untap asks again as it resolves.
pub(super) const MOST_LIFE_ATTACKED: &[Scenario] = &[
    Scenario::new("Scourge of the Throne untaps every attacker and attacks again")
        .battlefield(P0, &[SCOURGE, ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOURGE),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::TriggerOrder, SCOURGE),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(SCOURGE, CounterKind::PlusOne, 1),
            ME.tapped(SCOURGE, 0),
            ME.tapped(ELK, 0),
            advance_to(1, TurnStep::EndOfCombat),
            // 6 and 2, which leave the player with less life than the attacker.
            THEM.life(12),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOURGE),
            ME.done_attacking(),
            stack(0),
            ME.tapped(SCOURGE, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(6),
        ]),
    Scenario::new("Scourge of the Throne does nothing to a player with less life")
        .life(P1, 19)
        .battlefield(P0, &[SCOURGE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOURGE),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(SCOURGE, CounterKind::PlusOne, 0),
            THEM.life(14),
        ]),
    // The counter is still put on it, and the "if" fails.
    Scenario::new("A player who lost life since isn't attacked with the most life")
        .interaction(&[BOLT])
        .battlefield(P0, &[SCOURGE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCOURGE),
            ME.chooses(DecisionKind::TriggerOrder, SCOURGE),
            stack(2),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            Resolve,
            Resolve,
            ME.counters(SCOURGE, CounterKind::PlusOne, 1),
            ME.tapped(SCOURGE, 1),
        ]),
    // It was attacking as it last existed (CR 608.2h), so the others untap.
    Scenario::new("Scourge of the Throne that died still untaps the other attackers")
        .interaction(&[MURDER])
        .battlefield(P0, &[SCOURGE, ELK])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(SCOURGE),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::TriggerOrder, SCOURGE),
            stack(2),
            THEM.casts(MURDER),
            THEM.targets(SCOURGE),
            Resolve,
            ME.controls(SCOURGE, 0),
            Resolve,
            ME.tapped(ELK, 0),
        ]),
];

/// The commander is cast on the first turn and attacks on the next.
pub(super) const WITH_A_COMMANDER: &[Scenario] = &[
    Scenario::new("Ainok Strike Leader makes a Goblin against each opponent")
        .seats(3)
        .battlefield(P0, &[LEADER, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LEADER),
            attacks(ME, THEM),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.attacking(GOBLIN, 2),
            ME.tapped(GOBLIN, 2),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            THIRD.life(19),
        ]),
    Scenario::new("Ainok Strike Leader ignores an attack without it or the commander")
        .battlefield(P0, &[LEADER, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            ME.controls(GOBLIN, 0),
        ]),
    Scenario::new("Ainok Strike Leader sees its controller's commander attack alone")
        .format(GameFormat::Commander)
        .command_zone(P0, &[ELK])
        .command_zone(P1, &[BEARS])
        .permanents(P0, &[Permanent::new(LEADER).sick()])
        .battlefield(P0, &[ISLAND, ISLAND])
        .library(P0, ISLANDS)
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(ELK),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.attacking(GOBLIN, 1),
        ]),
    Scenario::new("Ainok Strike Leader triggers once for itself and the commander")
        .format(GameFormat::Commander)
        .command_zone(P0, &[ELK])
        .command_zone(P1, &[BEARS])
        .permanents(P0, &[Permanent::new(LEADER).sick()])
        .battlefield(P0, &[ISLAND, ISLAND])
        .library(P0, ISLANDS)
        .library(P1, ISLANDS)
        .actions(&[
            ME.casts(ELK),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.attacks_with(LEADER),
            stack(1),
            Resolve,
            ME.controls(GOBLIN, 1),
        ]),
];

/// One trigger for each player attacked, each about a creature of that player's.
pub(super) const A_COWARD_FOR_EACH: &[Scenario] = &[
    Scenario::new("Gornog makes a Coward of each player its Warriors attack")
        .seats(3)
        .interaction(&[INTIMIDATOR])
        .battlefield(P0, &[GORNOG, INTIMIDATOR])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GORNOG),
            attacks(ME, THEM),
            ME.attacks_with(INTIMIDATOR),
            attacks(ME, THIRD),
            ME.chooses(DecisionKind::TriggerOrder, GORNOG),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.has_subtype(BEARS, vellum_card::Subtype::Coward, true),
            THEM.has_subtype(BEARS, vellum_card::Subtype::Bear, false),
            THIRD.has_subtype(WOLF, vellum_card::Subtype::Coward, true),
            // Two Cowards, neither of which can block a Warrior.
            ME.pt(GORNOG, 4, 3),
            ME.pt(INTIMIDATOR, 7, 5),
            advance_to(1, TurnStep::PostcombatMain),
            ME.pt(GORNOG, 2, 3),
        ]),
    Scenario::new("Gornog ignores an attack by a creature that is no Warrior")
        .permanents(
            P0,
            &[Permanent::new(GORNOG).tapped(), Permanent::new(BEARS)],
        )
        .battlefield(P1, &[WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(0),
            THEM.has_subtype(WOLF, vellum_card::Subtype::Coward, false),
        ]),
];
