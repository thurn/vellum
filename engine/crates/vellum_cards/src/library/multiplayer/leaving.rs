//! What happens to a card when a player leaves a three-seat game ([CR 800.4a]). Each player
//! leaves by conceding ([CR 104.3a]).
//!
//! [CR 104.3a]: https://yawgatog.com/resources/magic-rules/#R1043a
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

use vellum_card::{Castings, CounterKind, FaceIx, PlayerDesignation};
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, P3, Permanent, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to, stack};

use super::{ADELINE, BOLT, GRISELBRAND, POD, REKI, URZA, attacks};
use crate::names;

/// [`POD`] with cards to draw, so that no player loses by drawing from an empty library.
const STOCKED: Scenario = POD
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8]);

const fn concedes(player: Seat) -> Action {
    Action::Concede { player }
}

const fn keeps(player: Seat) -> Action {
    Player(player).answers(DecisionKind::KeepOrMulligan, Pick::Keep)
}

/// P0's Palace Jailer, about to be cast to make P0 the monarch and exile P1's Grizzly Bears.
const JAILED: Scenario = STOCKED
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::PALACE_JAILER])
    .battlefield(P0, &[names::PLAINS; 4])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .battlefield(P2, &[names::WETLAND_SAMBAR]);

const JAIL: [Action; 5] = [
    Player(P0).casts(names::PALACE_JAILER),
    Resolve,
    Player(P0).chooses(DecisionKind::TriggerOrder, names::PALACE_JAILER),
    Player(P0).targets(names::GRIZZLY_BEARS),
    Resolve,
];

/// "If the monarch leaves the game, the player whose turn it is immediately becomes the
/// monarch. If the player whose turn it is has left the game, instead the next player in turn
/// order becomes the monarch."
pub const JAILER_MONARCH_LEAVES: &[Scenario] = &[
    JAILED
        .titled("the monarch leaving on another player's turn passes the crown to that player")
        .actions(&[
            JAIL[0],
            JAIL[1],
            JAIL[2],
            JAIL[3],
            JAIL[4],
            Resolve,
            Player(P0).designation(PlayerDesignation::Monarch, true),
            advance_to(3, TurnStep::PrecombatMain),
            concedes(P0),
            Player(P2).designation(PlayerDesignation::Monarch, true),
            Player(P1).designation(PlayerDesignation::Monarch, false),
        ]),
    JAILED
        .titled("the monarch leaving on their own turn passes the crown to the next player")
        .actions(&[
            JAIL[0],
            JAIL[1],
            JAIL[2],
            JAIL[3],
            JAIL[4],
            Resolve,
            concedes(P0),
            Player(P1).designation(PlayerDesignation::Monarch, true),
            Player(P2).designation(PlayerDesignation::Monarch, false),
        ]),
];

/// Any opponent becoming the monarch returns the exiled card, not only its controller. P2
/// takes the crown with combat damage and P1's creature returns.
pub const JAILER_ANY_OPPONENT: &[Scenario] = &[JAILED
    .titled("any opponent becoming the monarch returns the card Palace Jailer exiled")
    .actions(&[
        JAIL[0],
        JAIL[1],
        JAIL[2],
        JAIL[3],
        JAIL[4],
        Resolve,
        Player(P1).controls(names::GRIZZLY_BEARS, 0),
        advance_to(3, TurnStep::BeginningOfCombat),
        Player(P2).passes(),
        Player(P2).attacks_with(names::WETLAND_SAMBAR),
        attacks(Player(P2), Player(P0)),
        Player(P0).answers(DecisionKind::Blocker, Pick::Done),
        advance_to(3, TurnStep::PostcombatMain),
        Player(P2).designation(PlayerDesignation::Monarch, true),
        Player(P1).controls(names::GRIZZLY_BEARS, 1),
    ])];

/// Forth Eorlingas! makes P0 the monarch as its Knight deals combat damage to P1.
const CROWNED: Scenario = STOCKED
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::FORTH_EORLINGAS])
    .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS]);

const CROWN: [Action; 7] = [
    Player(P0).casts(names::FORTH_EORLINGAS),
    Player(P0).x(1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    Player(P0).passes(),
    Player(P0).attacks_with("Human Knight Token"),
    attacks(Player(P0), Player(P1)),
];

/// "If the monarch leaves the game during another player's turn, that player becomes the
/// monarch. If the monarch leaves the game during their turn, the next player in turn order
/// becomes the monarch."
pub const FORTH_MONARCH_LEAVES: &[Scenario] = &[
    CROWNED
        .titled("a Forth Eorlingas! monarch leaving on another turn passes the crown to it")
        .actions(&[
            CROWN[0],
            CROWN[1],
            CROWN[2],
            CROWN[3],
            CROWN[4],
            CROWN[5],
            CROWN[6],
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).designation(PlayerDesignation::Monarch, true),
            advance_to(3, TurnStep::PrecombatMain),
            concedes(P0),
            Player(P2).designation(PlayerDesignation::Monarch, true),
        ]),
    CROWNED
        .titled("a Forth Eorlingas! monarch leaving on their turn passes the crown on")
        .actions(&[
            CROWN[0],
            CROWN[1],
            CROWN[2],
            CROWN[3],
            CROWN[4],
            CROWN[5],
            CROWN[6],
            advance_to(1, TurnStep::PostcombatMain),
            concedes(P0),
            Player(P1).designation(PlayerDesignation::Monarch, true),
        ]),
];

/// Lethal combat damage to the monarch takes them out of the game, so their "becomes the
/// monarch" trigger never resolves, and the attacker's controller is monarch because it is
/// their turn.
pub const FORTH_LETHAL: &[Scenario] = &[POD
    .titled("lethal combat damage to the monarch still crowns the attacking player")
    .interaction(&[ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::PrecombatMain)
    .life(P1, 2)
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8])
    .hand(P1, &[names::FORTH_EORLINGAS])
    .battlefield(P1, &[names::MOUNTAIN, names::PLAINS, names::PLAINS])
    .battlefield(P2, &[names::GRIZZLY_BEARS])
    .actions(&[
        Player(P1).casts(names::FORTH_EORLINGAS),
        Player(P1).x(1),
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        Player(P1).passes(),
        Player(P1).attacks_with("Human Knight Token"),
        attacks(Player(P1), Player(P2)),
        Player(P2).answers(DecisionKind::Blocker, Pick::Done),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P1).designation(PlayerDesignation::Monarch, true),
        advance_to(3, TurnStep::BeginningOfCombat),
        Player(P2).passes(),
        Player(P2).attacks_with(names::GRIZZLY_BEARS),
        attacks(Player(P2), Player(P1)),
        advance_to(3, TurnStep::PostcombatMain),
        Player(P2).designation(PlayerDesignation::Monarch, true),
        stack(0),
    ])];

/// Brutal Cathar's owner leaving takes the Cathar with them, so the exiled creature returns.
pub const CATHAR_OWNER_LEAVES: &[Scenario] = &[STOCKED
    .titled("Brutal Cathar's owner leaving returns the exiled creature")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::BRUTAL_CATHAR])
    .battlefield(P0, &[names::PLAINS; 3])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .battlefield(P2, &[names::WETLAND_SAMBAR])
    .actions(&[
        Player(P0).casts(names::BRUTAL_CATHAR),
        Resolve,
        Player(P0).targets(names::GRIZZLY_BEARS),
        Resolve,
        Player(P1).has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        concedes(P0),
        Player(P1).controls(names::GRIZZLY_BEARS, 1),
    ])];

/// A creature put onto the battlefield under the control of a player who then leaves is
/// exiled, since it is not theirs to take.
pub const REANIMATE_LEAVES: &[Scenario] = &[STOCKED
    .titled("a reanimated creature is exiled when its controller leaves")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::REANIMATE])
    .battlefield(P0, &[names::SWAMP])
    .graveyard(P1, &[names::GRIZZLY_BEARS])
    .actions(&[
        Player(P0).casts(names::REANIMATE),
        Resolve,
        Player(P0).controls(names::GRIZZLY_BEARS, 1),
        concedes(P0),
        Player(P1).has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        Player(P1).controls(names::GRIZZLY_BEARS, 0),
    ])];

pub const ELDEST_REBORN_LEAVES: &[Scenario] = &[STOCKED
    .titled("The Eldest Reborn's creature is exiled when its controller leaves")
    .interaction(&[ADELINE, URZA, REKI])
    .at(4, P0, TurnStep::Upkeep)
    .permanents(
        P0,
        &[Permanent::new(names::THE_ELDEST_REBORN).counters(CounterKind::Lore, 2)],
    )
    .graveyard(P1, &[names::GRIZZLY_BEARS])
    .actions(&[
        advance_to(4, TurnStep::PrecombatMain),
        Resolve,
        Player(P0).controls(names::GRIZZLY_BEARS, 1),
        concedes(P0),
        Player(P1).has(Zone::Exile, names::GRIZZLY_BEARS, 1),
    ])];

/// Karn exiles P1's creature, restarts the game with it under P0, and P0 leaves.
pub const KARN_LEAVER: &[Scenario] = &[STOCKED
    .titled("a player who leaves a game Karn restarted has the permanents it gave them exiled")
    .interaction(&[ADELINE, URZA, REKI])
    .permanents(
        P0,
        &[Permanent::new(names::KARN_LIBERATED).counters(CounterKind::Loyalty, 17)],
    )
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .actions(&[
        Player(P0).activates(names::KARN_LIBERATED, 1),
        Player(P0).targets(names::GRIZZLY_BEARS),
        Resolve,
        advance_to(4, TurnStep::PrecombatMain),
        Player(P0).activates(names::KARN_LIBERATED, 2),
        Resolve,
        keeps(P0),
        keeps(P1),
        keeps(P2),
        advance_to(1, TurnStep::Upkeep),
        Player(P0).controls(names::GRIZZLY_BEARS, 1),
        concedes(P0),
        Player(P1).has(Zone::Exile, names::GRIZZLY_BEARS, 1),
    ])];

/// A commander Karn exiled, rather than one moved to the command zone, stays exiled through
/// the restart and enters the battlefield when Karn's ability finishes.
pub const KARN_EXILED_COMMANDER: &[Scenario] = &[STOCKED
    .titled("a commander exiled with Karn enters the battlefield after the restart")
    .interaction(&[ADELINE, URZA, REKI])
    .command_zone(P1, &[])
    .commander(P1, URZA)
    .permanents(
        P0,
        &[Permanent::new(names::KARN_LIBERATED).counters(CounterKind::Loyalty, 17)],
    )
    .battlefield(P1, &[URZA])
    .actions(&[
        Player(P0).activates(names::KARN_LIBERATED, 1),
        Player(P0).targets(URZA),
        Resolve,
        Player(P1).no(),
        advance_to(4, TurnStep::PrecombatMain),
        Player(P0).activates(names::KARN_LIBERATED, 2),
        Resolve,
        keeps(P0),
        keeps(P1),
        keeps(P2),
        advance_to(1, TurnStep::Upkeep),
        Player(P0).controls(URZA, 1),
        Player(P1).has(Zone::Command, URZA, 0),
    ])];

const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;

/// After a restart a commander cast twice before costs its printed {R} again, and no commander
/// damage is left.
pub const KARN_RESETS: &[Scenario] = &[STOCKED
    .titled("Karn's restart resets commander tax and commander damage")
    .interaction(&[URZA, REKI, RAGAVAN])
    .command_zone(P0, &[])
    .commander(P0, RAGAVAN)
    .command_zone(P0, &[RAGAVAN])
    .commander_casts(P0, 2)
    .commander_damage(P1, P0, 10)
    .permanents(
        P0,
        &[Permanent::new(names::KARN_LIBERATED).counters(CounterKind::Loyalty, 14)],
    )
    .library(P0, &[names::MOUNTAIN; 8])
    .actions(&[
        Player(P0).activates(names::KARN_LIBERATED, 2),
        Resolve,
        keeps(P0),
        keeps(P1),
        keeps(P2),
        advance_to(1, TurnStep::PrecombatMain),
        Player(P0).commander_damage_to(P1, 0),
        Player(P0).plays(names::MOUNTAIN),
        Player(P0).casts(RAGAVAN),
        Resolve,
        Player(P0).controls(RAGAVAN, 1),
    ])];

const SIEGE: &str = names::INVASION_OF_ZENDIKAR;

/// P1 protects the Siege and leaves while it is attacked: it takes the damage, and then P2
/// protects it, and may block for it.
pub const PROTECTOR_LEAVES: &[Scenario] = &[STOCKED
    .titled("a battle whose protector leaves gets a new one once no creature attacks it")
    .interaction(&[ADELINE, URZA, REKI, names::WHITE_KNIGHT])
    .permanents(
        P0,
        &[Permanent::new(SIEGE).counters(CounterKind::Defense, 3)],
    )
    .battlefield(P0, &[names::GRIZZLY_BEARS])
    .battlefield(P2, &[names::WHITE_KNIGHT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(names::GRIZZLY_BEARS),
        Player(P0).chooses(DecisionKind::AttackTarget, SIEGE),
        concedes(P1),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P0).counters(SIEGE, CounterKind::Defense, 1),
        advance_to(2, TurnStep::BeginningOfCombat),
        Player(P2).passes(),
        Player(P2).done_attacking(),
        advance_to(3, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(names::GRIZZLY_BEARS),
        Player(P0).chooses(DecisionKind::AttackTarget, SIEGE),
        Player(P2).chooses(DecisionKind::Blocker, names::WHITE_KNIGHT),
        advance_to(3, TurnStep::PostcombatMain),
        Player(P0).counters(SIEGE, CounterKind::Defense, 1),
    ])];

/// Attacks the Siege with P0's Grizzly Bears on P0's first turn, up to the block.
const ATTACK_SIEGE: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    Player(P0).passes(),
    Player(P0).attacks_with(names::GRIZZLY_BEARS),
    Player(P0).chooses(DecisionKind::AttackTarget, SIEGE),
];

/// The Siege's controller chooses which opponent protects it: as it enters, and again when its
/// protector has left the game. Only the protector may block for it, so the block shows who
/// was chosen.
pub const PROTECTOR_CHOSEN: &[Scenario] = &[
    STOCKED
        .titled("a Siege's controller chooses the second opponent to protect it as it enters")
        .interaction(&[ADELINE, URZA, REKI, names::WHITE_KNIGHT])
        .hand(P0, &[SIEGE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::GRIZZLY_BEARS,
            ],
        )
        .battlefield(P2, &[names::WHITE_KNIGHT])
        .actions(&[
            Player(P0).casts(SIEGE),
            Resolve,
            Player(P0).chooses_player(Player(P2)),
            Resolve,
            Player(P0).picks_up_to(names::PLAINS),
            Player(P0).picks_up_to(names::PLAINS),
            ATTACK_SIEGE[0],
            ATTACK_SIEGE[1],
            ATTACK_SIEGE[2],
            ATTACK_SIEGE[3],
            Player(P2).chooses(DecisionKind::Blocker, names::WHITE_KNIGHT),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).counters(SIEGE, CounterKind::Defense, 3),
        ]),
    STOCKED
        .titled("a Siege's controller chooses its new protector when the old one leaves")
        .seats(4)
        .interaction(&[ADELINE, URZA, REKI, GRISELBRAND, names::WHITE_KNIGHT])
        .command_zone(P3, &[GRISELBRAND])
        .library(P3, &[names::SWAMP; 8])
        .permanents(
            P0,
            &[Permanent::new(SIEGE).counters(CounterKind::Defense, 3)],
        )
        .battlefield(P0, &[names::GRIZZLY_BEARS])
        .battlefield(P3, &[names::WHITE_KNIGHT])
        .actions(&[
            concedes(P1),
            Player(P0).chooses_player(Player(P3)),
            ATTACK_SIEGE[0],
            ATTACK_SIEGE[1],
            ATTACK_SIEGE[2],
            ATTACK_SIEGE[3],
            Player(P3).chooses(DecisionKind::Blocker, names::WHITE_KNIGHT),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).counters(SIEGE, CounterKind::Defense, 3),
        ]),
];

/// A player who leaves with the initiative passes it to the active player, who ventures.
pub const INITIATIVE_HOLDER_LEAVES: &[Scenario] = &[STOCKED
    .titled("the active player takes the initiative from a player who leaves")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::CAVES_OF_CHAOS_ADVENTURER])
    .battlefield(P0, &[names::MOUNTAIN; 4])
    .actions(&[
        Player(P0).casts(names::CAVES_OF_CHAOS_ADVENTURER),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        Player(P0).picks_up_to(names::PLAINS),
        advance_to(3, TurnStep::PrecombatMain),
        concedes(P0),
        Player(P2).designation(PlayerDesignation::Initiative, true),
        Player(P1).designation(PlayerDesignation::Initiative, false),
    ])];

/// A player who lost life and then left still counts for spectacle.
pub const SPECTACLE_LEAVER: &[Scenario] = &[STOCKED
    .titled("spectacle is offered for an opponent who lost life and then left")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .life(P1, 3)
    .hand(P0, &[BOLT, names::SKEWER_THE_CRITICS])
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(BOLT),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Action::Cast {
            player: P0,
            card: names::SKEWER_THE_CRITICS,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P2).life(37),
    ])];

const TRACKER: &str = names::TROVE_TRACKER;

/// Encore makes one token for each opponent still in the game.
pub const ENCORE_AFTER_A_LEAVER: &[Scenario] = &[STOCKED
    .titled("encore makes no token for an opponent who has left")
    .interaction(&[ADELINE, URZA, REKI])
    .graveyard(P0, &[TRACKER])
    .battlefield(P0, &[names::ISLAND; 7])
    .actions(&[
        concedes(P1),
        Player(P0).activates(TRACKER, 1),
        Resolve,
        Player(P0).controls(TRACKER, 1),
    ])];

/// A stolen creature phased out with its thief's Teferi's Protection stays phased out when
/// the thief leaves, until the untap step after the thief's turn would have begun.
pub const PHASED_OUT_THIEF_LEAVES: &[Scenario] = &[STOCKED
    .titled("a stolen creature stays phased out until its departed thief's turn has passed")
    .interaction(&[ADELINE, URZA, REKI, names::CONTROL_MAGIC])
    .hand(P0, &[names::CONTROL_MAGIC, names::TEFERIS_PROTECTION])
    .battlefield(
        P0,
        &[
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .actions(&[
        Player(P0).casts(names::CONTROL_MAGIC),
        Resolve,
        Player(P0).casts(names::TEFERIS_PROTECTION),
        Resolve,
        concedes(P0),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).controls(names::GRIZZLY_BEARS, 0),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P1).controls(names::GRIZZLY_BEARS, 0),
        advance_to(4, TurnStep::PrecombatMain),
        Player(P1).controls(names::GRIZZLY_BEARS, 1),
    ])];

/// P2 concedes while choosing what to block with P1's creature. P1 already had their turn to
/// declare blockers, so the creature returns to them and the attacker deals damage to P1.
pub const STOLEN_BLOCKER_RETURNS: &[Scenario] = &[STOCKED
    .titled("a stolen blocker returns to its owner when its controller concedes mid-declaration")
    .interaction(&[ADELINE, URZA, REKI])
    .at(3, P2, TurnStep::PrecombatMain)
    .hand(P2, &[names::CONTROL_MAGIC])
    .battlefield(P2, &[names::ISLAND; 4])
    .battlefield(P1, &[names::COLOSSAL_DREADMAW])
    .battlefield(
        P0,
        &[
            names::GRIZZLY_BEARS,
            names::HILL_GIANT,
            names::WETLAND_SAMBAR,
        ],
    )
    .actions(&[
        Player(P2).casts(names::CONTROL_MAGIC),
        Player(P2).targets(names::COLOSSAL_DREADMAW),
        Resolve,
        advance_to(4, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(names::GRIZZLY_BEARS),
        attacks(Player(P0), Player(P1)),
        Player(P0).attacks_with(names::HILL_GIANT),
        attacks(Player(P0), Player(P2)),
        Player(P0).attacks_with(names::WETLAND_SAMBAR),
        attacks(Player(P0), Player(P2)),
        Player(P2).chooses(DecisionKind::Blocker, names::COLOSSAL_DREADMAW),
        Player(P2).deciding(DecisionKind::BlockTarget, 2),
        concedes(P2),
        advance_to(4, TurnStep::PostcombatMain),
        Player(P1).controls(names::COLOSSAL_DREADMAW, 1),
        Player(P1).life(38),
    ])];

/// A kicked Orim's Chant says that creatures can't attack this turn. Its caster leaving ends no
/// such effect: only "any effects which give that player control of any objects or players end".
pub const A_BAN_OUTLASTS_ITS_MAKER: &[Scenario] = &[STOCKED
    .titled("creatures still can't attack this turn after the player who said so has left")
    .interaction(&[ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::Upkeep)
    .hand(P0, &[names::ORIMS_CHANT])
    .battlefield(P0, &[names::PLAINS; 2])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .actions(&[
        Action::Cast {
            player: P0,
            card: names::ORIMS_CHANT,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Player(P0).targets_player(Player(P1)),
        // It resolves, as nobody can respond.
        advance_to(2, TurnStep::PrecombatMain),
        concedes(P0),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P1).tapped(names::GRIZZLY_BEARS, 0),
        Player(P2).life(40),
    ])];

/// A shield over everything outlasts the player who made it, for the permanents of those who stay
/// as for the players: it is no control effect, so it lasts for the turn it names.
pub const A_SHIELD_OUTLASTS_ITS_MAKER: &[Scenario] = &[STOCKED
    .titled("damage to a permanent is still prevented this turn after the shield's maker has left")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .at(2, P1, TurnStep::Upkeep)
    .hand(P0, &[names::REPEL_THE_ABOMINABLE])
    .battlefield(P0, &[names::PLAINS; 2])
    .hand(P1, &[BOLT])
    .battlefield(P1, &[names::MOUNTAIN])
    .battlefield(P2, &[names::GRIZZLY_BEARS])
    .actions(&[
        Player(P1).passes(),
        Player(P0).casts(names::REPEL_THE_ABOMINABLE),
        Resolve,
        concedes(P0),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).casts(BOLT),
        Player(P1).targets(names::GRIZZLY_BEARS),
        Resolve,
        Player(P1).has(Zone::Graveyard, BOLT, 1),
        Player(P2).controls(names::GRIZZLY_BEARS, 1),
    ])];
