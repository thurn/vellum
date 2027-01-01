//! Multiplayer games ([CR 800]), attacking several players ([CR 802]) and the Commander
//! variant ([CR 903]). Every scenario is a three-seat Commander game whose commanders start in
//! the command zone, because the `XMage` test setup can put a commander nowhere else and can't
//! start a game with commander casts or commander damage already counted. P0's turn is
//! followed by P1's, then P2's.
//!
//! [CR 800]: https://yawgatog.com/resources/magic-rules/#R800
//! [CR 802]: https://yawgatog.com/resources/magic-rules/#R802
//! [CR 903]: https://yawgatog.com/resources/magic-rules/#R903

mod arriving_attackers;
mod choosing;
mod choosing_together;
mod entering;
mod leaving;
mod limited_attacks;
mod losing;
mod teams;

use arriving_attackers::{
    HEROES_OF_EACH_PLAYER, NINJA_FOR_EACH_OPPONENT, OPPONENTS_ATTACKED, REVEALED_ATTACKER,
    SHREDDER_FOR_EACH_OTHER, STOLEN_ATTACKER, STOLEN_CREATURE_BLINKED,
};
use choosing::{
    A_TAX_OFF_EACH_TURN, CARPET_TARGETS, COMBINED_IDENTITY, COMMANDER_COMPANION,
    COMMANDER_WITHOUT_ABILITIES, DREAMS_EVERY_OPPONENT, FATESEALED_OPPONENT, HERO_TOKEN_DEFENDERS,
    MELDED_COMMANDER, ONE_WITNESS, PILE_CHOOSER, RIDER_TOKEN_DEFENDER, SEPARATE_DAMAGE,
    TOWERSHELL_DEFENDER, TRAPPED_OPPONENT, TRIBUTE_CHOICE, TWO_COMMANDERS, TWO_THIEVES,
};
use choosing_together::{
    ANY_OPPONENT_SACRIFICES, BANDITS_TALENT_CHOICES, GIFT_CHOICE, GIFT_PERMANENT_CHOICE,
    SABERTOOTH_COMMANDER,
};
use entering::{AUDIENCE_OPPONENT, FOOD_FOR_EACH_PLAYER, ONE_NAME_FROM_TWO_HANDS};
use leaving::{
    A_BAN_OUTLASTS_ITS_MAKER, A_SHIELD_OUTLASTS_ITS_MAKER, CATHAR_OWNER_LEAVES,
    ELDEST_REBORN_LEAVES, ENCORE_AFTER_A_LEAVER, FORTH_LETHAL, FORTH_MONARCH_LEAVES,
    INITIATIVE_HOLDER_LEAVES, JAILER_ANY_OPPONENT, JAILER_MONARCH_LEAVES, KARN_EXILED_COMMANDER,
    KARN_LEAVER, KARN_RESETS, PHASED_OUT_THIEF_LEAVES, PROTECTOR_CHOSEN, PROTECTOR_LEAVES,
    REANIMATE_LEAVES, SPECTACLE_LEAVER, STOLEN_BLOCKER_RETURNS,
};
use limited_attacks::{
    GAMBIT_REDIRECTS, MIRRI_SPARES_ONE, TRUCE_BETWEEN_TWO, XANTCHA_SPARES_HER_OWNER,
};
use losing::CHOSEN_PLAYER_LOSES;
use teams::{
    AURORA_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR, AZRA_BLADESEEKER_OFFERS_BOTH_TEAMMATES,
    BULL_RUSH_BRUISER_COUNTS_A_TEAMMATES_WARRIOR, COMBO_ATTACK_TAKES_A_TEAMMATES_CREATURE,
    DECORATED_CHAMPION_SEES_A_TEAMMATE, DWARVEN_LIGHTSMITH_PUMPS_A_TEAMMATE,
    IMPERIAL_MASK_COPIES_ITSELF_FOR_A_TEAMMATE, KHORVATH_BRIGHTFLAME_HASTES_A_TEAMMATE,
    NIMBUS_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR, PIR_ADDS_A_COUNTER_FOR_A_TEAMMATE,
    REGNA_COUNTS_A_TEAMMATES_LIFE, RUSHBLADE_COMMANDER_HASTES_A_TEAMMATE,
    SICKLE_DANCER_COUNTS_A_TEAMMATES_WARRIOR, SIZZLE_SPARES_A_TEAMMATE,
    SYLVIA_BRIGHTSPEAR_STRIKES_FOR_A_TEAMMATE, THRASHER_BRUTE_SEES_A_TEAMMATE,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use crate::names;

pub(super) const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
pub(super) const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
pub(super) const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const GRISELBRAND: &str = names::GRISELBRAND;
const BOLT: &str = names::LIGHTNING_BOLT;

/// A three-seat Commander game in its first turn, with each test-bed commander in its owner's
/// command zone.
pub(super) const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[ADELINE])
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI]);

pub(super) const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// As [CR 800.4a] says, "When a player leaves the game, all objects (see rule 109) owned by that
/// player leave the game and any effects which give that player control of any objects or players
/// end." P1 steals P2's Colossal Dreadmaw with Control Magic and then loses to Lightning Bolt.
/// Control Magic leaves the game with its owner, so Dreadmaw goes back to P2, and the game goes on
/// between P0 and P2.
///
/// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
pub const LEAVE: &[Scenario] = &[POD
    .titled("a player who leaves the game takes their control effects with them")
    .interaction(&[names::COLOSSAL_DREADMAW, BOLT, ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::PrecombatMain)
    .life(P1, 3)
    .hand(P1, &[names::CONTROL_MAGIC])
    .battlefield(
        P1,
        &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
    )
    .battlefield(P2, &[names::COLOSSAL_DREADMAW])
    .hand(P0, &[BOLT])
    .battlefield(P0, &[names::MOUNTAIN])
    .library(P2, &[names::FOREST])
    .actions(&[
        Player(P1).casts(names::CONTROL_MAGIC),
        Resolve,
        Player(P1).controls(names::COLOSSAL_DREADMAW, 1),
        Player(P1).passes(),
        Player(P0).casts(BOLT),
        Player(P0).targets_player(Player(P1)),
        Player(P2).controls(names::COLOSSAL_DREADMAW, 1),
        Player(P1).controls(names::COLOSSAL_DREADMAW, 0),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).controls(names::COLOSSAL_DREADMAW, 1),
        Player(P0).life(40),
        Player(P2).life(40),
    ])];

/// The first opponent chooses a sacrifice before the second decides. Both
/// creatures should still be on the battlefield during that decision.
pub const OPPONENT_CHOICES: &[Scenario] = &[
    POD.titled("Acererak waits for all opponents before sacrificing their creatures")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[names::ACERERAK_THE_ARCHLICH])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .battlefield(P2, &[names::WETLAND_SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::ACERERAK_THE_ARCHLICH),
            attacks(Player(P0), Player(P1)),
            Resolve,
            Player(P1).yes(),
            Player(P2).deciding(DecisionKind::YesNo, 2),
            Player(P1).controls(names::GRIZZLY_BEARS, 1),
            Player(P2).yes(),
            Player(P1).has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
            Player(P2).has(Zone::Graveyard, names::WETLAND_SAMBAR, 1),
            Player(P0).controls("Zombie Token", 0),
        ]),
    POD.titled("Both opponents can sacrifice Opalescence to Acererak")
        .interaction(&[ADELINE, URZA, REKI, names::OPALESCENCE])
        .battlefield(P0, &[names::ACERERAK_THE_ARCHLICH])
        .battlefield(P1, &[names::OPALESCENCE])
        .battlefield(P2, &[names::OPALESCENCE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::ACERERAK_THE_ARCHLICH),
            attacks(Player(P0), Player(P1)),
            Resolve,
            Player(P1).yes(),
            Player(P2).deciding(DecisionKind::YesNo, 2),
            Player(P1).controls(names::OPALESCENCE, 1),
            Player(P2).yes(),
            Player(P1).has(Zone::Graveyard, names::OPALESCENCE, 1),
            Player(P2).has(Zone::Graveyard, names::OPALESCENCE, 1),
            Player(P0).controls("Zombie Token", 0),
        ]),
];

/// "Any opponent may sacrifice a creature of their choice." The first opponent's creature is still
/// on the battlefield while the second decides, and then both creatures are sacrificed at the same
/// time. Blood Spatter Analysis triggers "whenever one or more creatures die", so P0 mills one card
/// for one event and would mill two for two events.
pub const DEMON_SACRIFICES_TOGETHER: &[Scenario] = &[POD
    .titled("Desecration Demon waits for all opponents, and their creatures die as one event")
    .interaction(&[ADELINE, URZA, REKI, names::BLOOD_SPATTER_ANALYSIS])
    .battlefield(
        P0,
        &[names::DESECRATION_DEMON, names::BLOOD_SPATTER_ANALYSIS],
    )
    .battlefield(P1, &[names::GRIZZLY_BEARS, names::HILL_GIANT])
    .battlefield(P2, &[names::WETLAND_SAMBAR, names::HILL_GIANT])
    .library(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        Player(P1).yes(),
        Player(P1).picks(names::GRIZZLY_BEARS),
        Player(P2).deciding(DecisionKind::YesNo, 2),
        Player(P1).controls(names::GRIZZLY_BEARS, 1),
        Player(P2).yes(),
        Player(P2).picks(names::WETLAND_SAMBAR),
        Player(P1).has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
        Player(P2).has(Zone::Graveyard, names::WETLAND_SAMBAR, 1),
        Player(P0).pt(names::DESECRATION_DEMON, 7, 7),
        Resolve,
        Player(P0).has(Zone::Graveyard, names::SWAMP, 1),
    ])];

/// As [CR 802.3] says, "As the attacking player declares each attacking creature, they choose a
/// defending player, a planeswalker controlled by a defending player, or a battle protected by a
/// defending player for it to attack." And [CR 802.4a]: "A defending player can block only with
/// creatures they control. Those creatures can block only creatures attacking that player, a
/// planeswalker that player controls, or a battle that player protects." P0 attacks P1 with Grizzly
/// Bears and P2 with Savannah Lions, and each of them blocks the attacker coming at them, P1 first
/// (CR 802.4).
///
/// [CR 802.3]: https://yawgatog.com/resources/magic-rules/#R8023
/// [CR 802.4a]: https://yawgatog.com/resources/magic-rules/#R8024a
pub const ATTACK_TWO_PLAYERS: &[Scenario] = &[
    POD.titled("two attackers attack two players, and each player blocks its own attacker")
        .interaction(&[
            ADELINE,
            URZA,
            REKI,
            names::SAVANNAH_LIONS,
            names::WHITE_KNIGHT,
            names::COLOSSAL_DREADMAW,
        ])
        .battlefield(P0, &[names::GRIZZLY_BEARS, names::SAVANNAH_LIONS])
        .battlefield(P1, &[names::WHITE_KNIGHT])
        .battlefield(P2, &[names::COLOSSAL_DREADMAW])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::GRIZZLY_BEARS),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(names::SAVANNAH_LIONS),
            attacks(Player(P0), Player(P2)),
            Player(P1).chooses(DecisionKind::Blocker, names::WHITE_KNIGHT),
            Player(P2).chooses(DecisionKind::Blocker, names::COLOSSAL_DREADMAW),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P0).has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
            Player(P0).has(Zone::Graveyard, names::SAVANNAH_LIONS, 1),
            Player(P1).controls(names::WHITE_KNIGHT, 1),
            Player(P2).controls(names::COLOSSAL_DREADMAW, 1),
            Player(P1).life(40),
            Player(P2).life(40),
        ]),
    // CR 802.4b: "When determining whether a defending player's blocks are legal, ignore any
    // creatures attacking other players and any blocking creatures controlled by other
    // players." P1's blocker is no company for P2's Mogg Flunkies, which can't block alone.
    POD.titled("another player's blocker doesn't let Mogg Flunkies block")
        .interaction(&[
            ADELINE,
            URZA,
            REKI,
            names::SAVANNAH_LIONS,
            names::WHITE_KNIGHT,
            names::MOGG_FLUNKIES,
        ])
        .battlefield(P0, &[names::GRIZZLY_BEARS, names::SAVANNAH_LIONS])
        .battlefield(P1, &[names::WHITE_KNIGHT])
        .battlefield(P2, &[names::MOGG_FLUNKIES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::GRIZZLY_BEARS),
            attacks(Player(P0), Player(P1)),
            Player(P0).attacks_with(names::SAVANNAH_LIONS),
            attacks(Player(P0), Player(P2)),
            Player(P1).chooses(DecisionKind::Blocker, names::WHITE_KNIGHT),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P2).life(38),
        ]),
];

/// As [CR 903.8] says, "A player may cast a commander they own from the command zone. A commander
/// cast from the command zone costs an additional {2} for each previous time the player casting it
/// has cast it from the command zone that game." P0 casts Reki for {2}{G}, then for {4}{G} and then
/// for {6}{G}, putting it back into the command zone each time P1's Lightning Bolt kills it:
/// fifteen lands pay for all three casts, Command Tower making Reki's green.
///
/// [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038
pub const COMMANDER_TAX: &[Scenario] = &[POD
    .titled("a commander costs {2} more for each earlier cast from the command zone")
    .interaction(&[BOLT, ADELINE, URZA, REKI])
    .command_zone(P0, &[REKI])
    .command_zone(P2, &[ADELINE])
    .battlefield(
        P0,
        &[
            names::COMMAND_TOWER,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .hand(P1, &[BOLT, BOLT])
    .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(REKI),
        Resolve,
        Player(P0).passes(),
        Player(P1).casts(BOLT),
        Player(P1).targets(REKI),
        Resolve,
        Player(P0).yes(),
        Player(P0).has(Zone::Command, REKI, 1),
        Player(P0).casts(REKI),
        Resolve,
        Player(P0).passes(),
        Player(P1).casts(BOLT),
        Player(P1).targets(REKI),
        Player(P0).yes(),
        Player(P0).casts(REKI),
        Resolve,
        Player(P0).controls(REKI, 1),
        Action::assert(Assertion::TappedMana {
            player: P0,
            count: 15,
        }),
    ])];

/// As [CR 903.9b] says, "If a commander would be put into its owner's hand or library from
/// anywhere, its owner may put it into the command zone instead." P1 returns P0's Adeline to its
/// owner's hand with Unsubstantiate, and P0 puts it into the command zone instead. Arcane Signet
/// makes one of Adeline's white mana.
///
/// [CR 903.9b]: https://yawgatog.com/resources/magic-rules/#R9039b
pub const BOUNCED_COMMANDER: &[Scenario] = &[POD
    .titled("a commander that would go to its owner's hand goes to the command zone")
    .interaction(&[names::UNSUBSTANTIATE, ADELINE, URZA, REKI])
    .battlefield(P0, &[names::PLAINS, names::PLAINS, names::ARCANE_SIGNET])
    .hand(P1, &[names::UNSUBSTANTIATE])
    .battlefield(P1, &[names::ISLAND, names::ISLAND])
    .actions(&[
        Player(P0).casts(ADELINE),
        Resolve,
        Player(P0).controls(ADELINE, 1),
        Player(P0).passes(),
        Player(P1).casts(names::UNSUBSTANTIATE),
        Player(P0).yes(),
        Player(P0).has(Zone::Command, ADELINE, 1),
        Player(P0).has(Zone::Hand, ADELINE, 0),
    ])];

/// As [CR 903.9a] says, "If a commander is in a graveyard or in exile and that object was put into
/// that zone since the last time state-based actions were checked, its owner may put it into the
/// command zone. This is a state-based action." P2's Lightning Bolt kills P0's Reki, and P0 moves
/// it from the graveyard to the command zone.
///
/// [CR 903.9a]: https://yawgatog.com/resources/magic-rules/#R9039a
pub const DEAD_COMMANDER: &[Scenario] = &[POD
    .titled("a commander put into a graveyard may go to the command zone")
    .interaction(&[BOLT, ADELINE, URZA])
    .command_zone(P0, &[REKI])
    .command_zone(P2, &[ADELINE])
    .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
    .hand(P2, &[BOLT])
    .battlefield(P2, &[names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(REKI),
        Resolve,
        Player(P0).passes(),
        Player(P2).casts(BOLT),
        Player(P2).targets(REKI),
        Player(P0).yes(),
        Player(P0).has(Zone::Command, REKI, 1),
        Player(P0).has(Zone::Graveyard, REKI, 0),
    ])];

const SWAMPS: &[&str] = &[names::SWAMP; 8];
const DRAWS: &[&str] = &[names::SWAMP; 3];

/// As [CR 704.6c] says, "In a Commander game, a player who's been dealt 21 or more combat damage by
/// the same commander over the course of the game loses the game." P0 casts Griselbrand and attacks
/// P1 with it on three turns: the third 7 damage is the 21st, so P1 loses with 19 life left, and
/// the game goes on between P0 and P2.
///
/// [CR 704.6c]: https://yawgatog.com/resources/magic-rules/#R7046c
pub const COMMANDER_DAMAGE: &[Scenario] = &[POD
    .titled("21 combat damage from one commander loses the game")
    .interaction(&[URZA, REKI])
    .command_zone(P0, &[GRISELBRAND])
    .battlefield(P0, SWAMPS)
    .library(P0, DRAWS)
    .library(P1, DRAWS)
    .library(P2, DRAWS)
    .actions(&[
        Player(P0).casts(GRISELBRAND),
        Resolve,
        advance_to(4, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(GRISELBRAND),
        attacks(Player(P0), Player(P1)),
        advance_to(4, TurnStep::EndOfCombat),
        Player(P0).commander_damage_to(P1, 7),
        advance_to(7, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(GRISELBRAND),
        attacks(Player(P0), Player(P1)),
        advance_to(7, TurnStep::EndOfCombat),
        Player(P0).commander_damage_to(P1, 14),
        Player(P1).life(26),
        advance_to(10, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(GRISELBRAND),
        attacks(Player(P0), Player(P1)),
        advance_to(10, TurnStep::EndOfCombat),
        Player(P0).commander_damage_to(P1, 21),
        Player(P2).life(40),
    ])];

/// Multiple player-controlling effects targeting the same player overwrite each other:
/// the last one to be created controls that player's turn ([CR 724.1a]).
///
/// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
pub const MINDSLAVER_OVERWRITE: &[Scenario] = &[POD
    .titled("Later Mindslaver overwrites earlier Mindslaver on the same player")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(
        P0,
        &[
            names::MINDSLAVER,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .battlefield(
        P2,
        &[
            names::MINDSLAVER,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .hand(P1, &[names::FOREST])
    .library(P0, &[names::PLAINS; 4])
    .library(P1, &[names::PLAINS; 4])
    .library(P2, &[names::PLAINS; 4])
    .actions(&[
        Player(P0).activates(names::MINDSLAVER, 0),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Player(P0).passes(),
        Player(P2).activates(names::MINDSLAVER, 0),
        Player(P2).targets_player(Player(P1)),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P2).plays(names::FOREST),
        Player(P1).controls(names::FOREST, 1),
    ])];

/// After one player in a three-player game loses, a Shahrazad subgame includes only the
/// remaining players; the eliminated player does not join the subgame ([CR 730.2]).
///
/// [CR 730.2]: https://yawgatog.com/resources/magic-rules/#R7302
pub const SHAHRAZAD_TWO_LEFT: &[Scenario] = &[
    POD.titled("Shahrazad after one player loses excludes the eliminated player from the subgame")
        .seed(1)
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .life(P2, 3)
        .hand(P0, &[BOLT, names::SHAHRAZAD])
        .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS])
        .library(P0, &[names::PLAINS; 10])
        .library(P1, &[names::ISLAND; 10])
        .library(P2, &[names::FOREST; 10])
        .actions(&[
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).casts(names::SHAHRAZAD),
            Resolve,
            Player(P0).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
            Player(P1).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
            advance_to(1, TurnStep::PrecombatMain),
            Player(P2).has_cards(Zone::Hand, 0),
            Player(P2).has_cards(Zone::Library, 0),
        ]),
    SHAHRAZAD_TWO_LEFT_SKIP_DRAW,
];

/// After one player in a three-player game loses, a Shahrazad subgame starts with two
/// players, so the starting player skips their first draw step ([CR 730.2], [CR 100.1a],
/// [CR 103.8a]).
///
/// [CR 100.1a]: https://yawgatog.com/resources/magic-rules/#R1001a
/// [CR 103.8a]: https://yawgatog.com/resources/magic-rules/#R1038a
/// [CR 730.2]: https://yawgatog.com/resources/magic-rules/#R7302
pub const SHAHRAZAD_TWO_LEFT_SKIP_DRAW: Scenario = POD
    .titled("Shahrazad after one player loses skips the subgame's first draw step")
    .seed(1)
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .life(P2, 3)
    .hand(P0, &[BOLT, names::SHAHRAZAD])
    .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS])
    .library(P0, &[names::PLAINS; 10])
    .library(P1, &[names::ISLAND; 10])
    .library(P2, &[names::FOREST; 10])
    .actions(&[
        Player(P0).casts(BOLT),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P0).casts(names::SHAHRAZAD),
        Resolve,
        Player(P0).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
        Player(P1).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
        advance_to(1, TurnStep::PrecombatMain),
        Player(P0).has_cards(Zone::Hand, 7),
    ]);

/// After one player in a three-player game loses, restarting with Karn Liberated begins a
/// two-player game whose starting player skips their first draw step ([CR 728.1],
/// [CR 100.1a], [CR 103.8a]).
///
/// [CR 100.1a]: https://yawgatog.com/resources/magic-rules/#R1001a
/// [CR 103.8a]: https://yawgatog.com/resources/magic-rules/#R1038a
/// [CR 728.1]: https://yawgatog.com/resources/magic-rules/#R7281
pub const KARN_TWO_LEFT: &[Scenario] = &[POD
    .titled("Karn Liberated restart after one player loses skips the first draw step")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .life(P2, 3)
    .hand(P0, &[BOLT])
    .battlefield(P0, &[names::MOUNTAIN])
    .permanents(
        P0,
        &[vellum_scenario::Permanent::new(names::KARN_LIBERATED)
            .counters(vellum_card::CounterKind::Loyalty, 14)],
    )
    .library(P0, &[names::PLAINS; 10])
    .library(P1, &[names::ISLAND; 10])
    .library(P2, &[names::FOREST; 10])
    .actions(&[
        Player(P0).casts(BOLT),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P0).activates(names::KARN_LIBERATED, 2),
        Resolve,
        Player(P0).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
        Player(P1).answers(DecisionKind::KeepOrMulligan, Pick::Keep),
        advance_to(1, TurnStep::PrecombatMain),
        Player(P0).has_cards(Zone::Hand, 7),
    ])];

/// "Target opponent loses life equal to the number of creatures they control" counts the
/// creatures of the targeted opponent alone. P1 has two creatures and P2 has one, so P1 loses 2
/// life and not 3, P2 loses none, and every creature is destroyed.
pub const TARGETED_OPPONENTS_CREATURES: &[Scenario] = &[POD
    .titled("only the targeted opponent's creatures count for the life they lose")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::VILLAINOUS_WRATH])
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .battlefield(P1, &[names::GRIZZLY_BEARS, names::GRIZZLY_BEARS])
    .battlefield(P2, &[names::WETLAND_SAMBAR])
    .actions(&[
        Player(P0).casts(names::VILLAINOUS_WRATH),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Player(P1).life(38),
        Player(P2).life(40),
        Player(P1).has(Zone::Graveyard, names::GRIZZLY_BEARS, 2),
        Player(P2).has(Zone::Graveyard, names::WETLAND_SAMBAR, 1),
    ])];

/// "As long as an opponent has 10 or less life" asks about each opponent alone. Bloodghast came
/// under its controller's control this turn, so only haste lets it attack. P2 at 10 is enough
/// while P1 has 40, though the two have 50 between them. With P2 at 11, only the bears may
/// attack.
pub const ONE_LOW_OPPONENT: &[Scenario] = &[
    POD.titled("one opponent at 10 life gives haste while another has 40")
        .interaction(&[ADELINE, URZA, REKI])
        .life(P2, 10)
        .permanents(P0, &[Permanent::new(names::BLOODGHAST).sick()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::BLOODGHAST),
            attacks(Player(P0), Player(P1)),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(38),
        ]),
    POD.titled("no haste while every opponent has more than 10 life")
        .interaction(&[ADELINE, URZA, REKI])
        .life(P2, 11)
        .permanents(P0, &[Permanent::new(names::BLOODGHAST).sick()])
        .battlefield(P0, &[names::GRIZZLY_BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            // The bears, or no more attackers.
            Player(P0).deciding(DecisionKind::Attacker, 2),
        ]),
];

/// Each of three players is dealt damage by their own nonbasic lands at once.
const LYNX_IN_A_POD: &[Scenario] = &[POD
    .titled("Sunspine Lynx deals each of three players damage for their own nonbasic lands")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[names::SUNSPINE_LYNX])
    .battlefield(P0, &[names::MOUNTAIN; 4])
    .battlefield(P1, &[crate::props::NONBASIC_LAND.card; 2])
    .battlefield(P2, &[crate::props::NONBASIC_LAND.card; 3])
    .actions(&[
        Player(P0).casts(names::SUNSPINE_LYNX),
        Resolve,
        Resolve,
        Player(P0).life(40),
        Player(P1).life(38),
        Player(P2).life(37),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ACERERAK_THE_ARCHLICH, OPPONENT_CHOICES),
    (names::DESECRATION_DEMON, DEMON_SACRIFICES_TOGETHER),
    (names::KAMBAL_PROFITEERING_MAYOR, FOOD_FOR_EACH_PLAYER),
    (names::CAPTIVE_AUDIENCE, AUDIENCE_OPPONENT),
    (names::ALHAMMARRET_HIGH_ARBITER, ONE_NAME_FROM_TWO_HANDS),
    (names::VILLAINOUS_WRATH, TARGETED_OPPONENTS_CREATURES),
    (names::BLOODGHAST, ONE_LOW_OPPONENT),
    (names::CONTROL_MAGIC, LEAVE),
    (names::GRIZZLY_BEARS, ATTACK_TWO_PLAYERS),
    (names::SUNSPINE_LYNX, LYNX_IN_A_POD),
    (names::COMMAND_TOWER, COMMANDER_TAX),
    (names::ARCANE_SIGNET, BOUNCED_COMMANDER),
    (names::REKI_THE_HISTORY_OF_KAMIGAWA, DEAD_COMMANDER),
    (names::GRISELBRAND, COMMANDER_DAMAGE),
    (names::MINDSLAVER, MINDSLAVER_OVERWRITE),
    (names::SHAHRAZAD, SHAHRAZAD_TWO_LEFT),
    (names::KARN_LIBERATED, KARN_TWO_LEFT),
    (names::PALACE_JAILER, JAILER_MONARCH_LEAVES),
    (names::PALACE_JAILER, JAILER_ANY_OPPONENT),
    (names::ORIMS_CHANT, A_BAN_OUTLASTS_ITS_MAKER),
    (names::REPEL_THE_ABOMINABLE, A_SHIELD_OUTLASTS_ITS_MAKER),
    (names::FORTH_EORLINGAS, FORTH_MONARCH_LEAVES),
    (names::FORTH_EORLINGAS, FORTH_LETHAL),
    (names::BRUTAL_CATHAR, CATHAR_OWNER_LEAVES),
    (names::REANIMATE, REANIMATE_LEAVES),
    (names::THE_ELDEST_REBORN, ELDEST_REBORN_LEAVES),
    (names::KARN_LIBERATED, KARN_LEAVER),
    (names::KARN_LIBERATED, KARN_EXILED_COMMANDER),
    (names::KARN_LIBERATED, KARN_RESETS),
    (names::INVASION_OF_ZENDIKAR, PROTECTOR_LEAVES),
    (names::INVASION_OF_ZENDIKAR, PROTECTOR_CHOSEN),
    (names::CAVES_OF_CHAOS_ADVENTURER, INITIATIVE_HOLDER_LEAVES),
    (names::SKEWER_THE_CRITICS, SPECTACLE_LEAVER),
    (names::TROVE_TRACKER, ENCORE_AFTER_A_LEAVER),
    (names::TEFERIS_PROTECTION, PHASED_OUT_THIEF_LEAVES),
    (names::CONTROL_MAGIC, STOLEN_BLOCKER_RETURNS),
    (names::CARPET_OF_FLOWERS, CARPET_TARGETS),
    (names::LURRUS_OF_THE_DREAM_DEN, COMMANDER_COMPANION),
    (names::FLAMERUSH_RIDER, RIDER_TOKEN_DEFENDER),
    (names::HERO_OF_BLADEHOLD, HERO_TOKEN_DEFENDERS),
    (names::MEANDERING_TOWERSHELL, TOWERSHELL_DEFENDER),
    (names::CURATOR_OF_DESTINIES, PILE_CHOOSER),
    (names::SPIN_INTO_MYTH, FATESEALED_OPPONENT),
    (names::NOTION_THIEF, TWO_THIEVES),
    (names::WITNESS_THE_END, ONE_WITNESS),
    (names::THUNDER_BRUTE, TRIBUTE_CHOICE),
    (names::BOOBY_TRAP, TRAPPED_OPPONENT),
    (names::DEFENSE_GRID, A_TAX_OFF_EACH_TURN),
    (names::UNDERWORLD_DREAMS, DREAMS_EVERY_OPPONENT),
    (names::GISELA_THE_BROKEN_BLADE, MELDED_COMMANDER),
    (names::GUT_TRUE_SOUL_ZEALOT, COMMANDER_WITHOUT_ABILITIES),
    (names::GUT_TRUE_SOUL_ZEALOT, TWO_COMMANDERS),
    (names::COMMAND_TOWER, COMBINED_IDENTITY),
    (names::ROGRAKH_SON_OF_ROHGAHH, SEPARATE_DAMAGE),
    (names::ZENOS_YAE_GALVUS, CHOSEN_PLAYER_LOSES),
    (names::INTO_THE_FLOOD_MAW, GIFT_CHOICE),
    (names::SCRAPSHOOTER, GIFT_PERMANENT_CHOICE),
    (names::INNOCENT_TRAVELER, ANY_OPPONENT_SACRIFICES),
    (names::BANDITS_TALENT, BANDITS_TALENT_CHOICES),
    (names::TEMUR_SABERTOOTH, SABERTOOTH_COMMANDER),
    (names::ENDLESS_FOOT_ASSAULT, NINJA_FOR_EACH_OPPONENT),
    (names::HEROES_IN_A_HALF_SHELL, HEROES_OF_EACH_PLAYER),
    (names::PARTY_DUDE, OPPONENTS_ATTACKED),
    (names::RAPH_MIKEY_TROUBLEMAKERS, REVEALED_ATTACKER),
    (names::SHARK_SHREDDER_KILLER_CLONE, STOLEN_ATTACKER),
    (names::SHREDDER_SHADOW_MASTER, SHREDDER_FOR_EACH_OTHER),
    (names::THE_NEUTRINOS, STOLEN_CREATURE_BLINKED),
    (names::ILLUSIONISTS_GAMBIT, GAMBIT_REDIRECTS),
    (names::MIRRI_WEATHERLIGHT_DUELIST, MIRRI_SPARES_ONE),
    (names::TENUOUS_TRUCE, TRUCE_BETWEEN_TWO),
    (names::XANTCHA_SLEEPER_AGENT, XANTCHA_SPARES_HER_OWNER),
    (names::SIZZLE, SIZZLE_SPARES_A_TEAMMATE),
    (
        names::BULL_RUSH_BRUISER,
        BULL_RUSH_BRUISER_COUNTS_A_TEAMMATES_WARRIOR,
    ),
    (
        names::SICKLE_DANCER,
        SICKLE_DANCER_COUNTS_A_TEAMMATES_WARRIOR,
    ),
    (
        names::DWARVEN_LIGHTSMITH,
        DWARVEN_LIGHTSMITH_PUMPS_A_TEAMMATE,
    ),
    (
        names::KHORVATH_BRIGHTFLAME,
        KHORVATH_BRIGHTFLAME_HASTES_A_TEAMMATE,
    ),
    (
        names::SYLVIA_BRIGHTSPEAR,
        SYLVIA_BRIGHTSPEAR_STRIKES_FOR_A_TEAMMATE,
    ),
    (
        names::NIMBUS_CHAMPION,
        NIMBUS_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR,
    ),
    (names::THRASHER_BRUTE, THRASHER_BRUTE_SEES_A_TEAMMATE),
    (
        names::IMPERIAL_MASK,
        IMPERIAL_MASK_COPIES_ITSELF_FOR_A_TEAMMATE,
    ),
    (
        names::RUSHBLADE_COMMANDER,
        RUSHBLADE_COMMANDER_HASTES_A_TEAMMATE,
    ),
    (
        names::DECORATED_CHAMPION,
        DECORATED_CHAMPION_SEES_A_TEAMMATE,
    ),
    (names::COMBO_ATTACK, COMBO_ATTACK_TAKES_A_TEAMMATES_CREATURE),
    (names::REGNA_THE_REDEEMER, REGNA_COUNTS_A_TEAMMATES_LIFE),
    (
        names::AURORA_CHAMPION,
        AURORA_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR,
    ),
    (
        names::AZRA_BLADESEEKER,
        AZRA_BLADESEEKER_OFFERS_BOTH_TEAMMATES,
    ),
    (
        names::PIR_IMAGINATIVE_RASCAL,
        PIR_ADDS_A_COUNTER_FOR_A_TEAMMATE,
    ),
];
