//! Commander tables for inspecting commanders, their abilities and commander damage.
//! The larger tables use the test decks led by Adeline, Urza, Reki and Griselbrand.
//! Each of those commanders has been cast before, and each player has taken combat
//! damage from another seat's commander.

use vellum_card_names::names::{
    ADELINE_RESPLENDENT_CATHAR, ALLIANCE_OF_ARMS, ARCANE_SIGNET, BARBARA_WRIGHT, BLOOD_ARTIST,
    BLUE_ELEMENTAL_BLAST, BRAINSTORM, CHROMATIC_LANTERN, CLAN_CRAFTER, CLARA_OSWALD, CONTROL_MAGIC,
    COUNTERSPELL, DARK_RITUAL, DRUDGE_SKELETONS, ELVISH_MYSTIC, FATAL_PUSH, FLAILING_MANTICORE,
    FOREST, GIANT_GROWTH, GLORIOUS_ANTHEM, GRISELBRAND, GRIZZLY_BEARS, GUT_TRUE_SOUL_ZEALOT,
    ISLAND, KALONIAN_HYDRA, KNIGHT_OF_GRACE, LEONIN_SCIMITAR, LETHAL_VAPORS, LLANOWAR_ELVES,
    LORD_OF_ATLANTIS, MOTHER_OF_RUNES, MOUNTAIN, MUDDLE_THE_EVER_CHANGING, NARSET_PARTER_OF_VEILS,
    NATURALIZE, NULL_ROD, NYXATHID, OONAS_PROWLER, OUST, PLAINS, REKI_THE_HISTORY_OF_KAMIGAWA,
    SMUGGLERS_COPTER, SNAPCASTER_MAGE, SNUFF_OUT, SOUL_WARDEN, SWAMP, SWORDS_TO_PLOWSHARES,
    TARMOGOYF, THE_SIXTH_DOCTOR, URZA_LORD_HIGH_ARTIFICER,
};
use vellum_engine::card::Colors;
use vellum_engine::{DecisionKind, Seat, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, P3, P4, P5, Permanent, Pick, Scenario};

use super::shorthand::choose;

/// Both companions lead a deck alongside a Doctor. Only Clara asks for a color.
const DOCTOR_COMPANIONS: Scenario = Scenario::new("opening-commander-color")
    .format(GameFormat::Commander)
    .command_zone(P0, &[CLARA_OSWALD, THE_SIXTH_DOCTOR])
    .command_zone(P1, &[BARBARA_WRIGHT, THE_SIXTH_DOCTOR])
    .library(P0, &[ISLAND; 12])
    .library(P1, &[PLAINS; 12]);

/// The permanents of the white seat, Adeline among them: 8 in all.
pub(super) const WHITE: &[Permanent] = &[
    Permanent::new(ADELINE_RESPLENDENT_CATHAR),
    Permanent::new(GLORIOUS_ANTHEM),
    Permanent::new(SOUL_WARDEN),
    Permanent::new(KNIGHT_OF_GRACE),
    Permanent::new(MOTHER_OF_RUNES).tapped(),
    Permanent::new(LEONIN_SCIMITAR),
    Permanent::new(PLAINS),
    Permanent::new(PLAINS),
];

/// The permanents of the blue seat, without Urza, which waits in the command zone: 7 in all.
pub(super) const BLUE: &[Permanent] = &[
    Permanent::new(NARSET_PARTER_OF_VEILS),
    Permanent::new(SNAPCASTER_MAGE),
    Permanent::new(LORD_OF_ATLANTIS),
    Permanent::new(SMUGGLERS_COPTER),
    Permanent::new(ARCANE_SIGNET),
    Permanent::new(ISLAND),
    Permanent::new(ISLAND).tapped(),
];

/// The permanents of the green seat, Reki among them: 7 in all.
pub(super) const GREEN: &[Permanent] = &[
    Permanent::new(REKI_THE_HISTORY_OF_KAMIGAWA),
    Permanent::new(LLANOWAR_ELVES),
    Permanent::new(ELVISH_MYSTIC),
    Permanent::new(TARMOGOYF),
    Permanent::new(KALONIAN_HYDRA).tapped(),
    Permanent::new(CHROMATIC_LANTERN),
    Permanent::new(FOREST),
];

/// The permanents of the black seat, without Griselbrand, which waits in the command zone: 6
/// in all.
pub(super) const BLACK: &[Permanent] = &[
    Permanent::new(BLOOD_ARTIST),
    Permanent::new(DRUDGE_SKELETONS),
    Permanent::new(NULL_ROD),
    Permanent::new(ARCANE_SIGNET),
    Permanent::new(SWAMP),
    Permanent::new(SWAMP).tapped(),
];

/// The permanents of a second black seat, Griselbrand among them: 7 in all.
const BLACK_LED: &[Permanent] = &[
    Permanent::new(GRISELBRAND),
    Permanent::new(BLOOD_ARTIST),
    Permanent::new(DRUDGE_SKELETONS),
    Permanent::new(NULL_ROD),
    Permanent::new(ARCANE_SIGNET),
    Permanent::new(SWAMP),
    Permanent::new(SWAMP),
];

/// The white seat's permanents while Adeline waits in the command zone, with the five Plains
/// her cast pays for with a tax of {2}: 9 in all. No permanent triggers as she enters.
const WHITE_WAITING: &[Permanent] = &[
    Permanent::new(GLORIOUS_ANTHEM),
    Permanent::new(KNIGHT_OF_GRACE),
    Permanent::new(MOTHER_OF_RUNES).tapped(),
    Permanent::new(LEONIN_SCIMITAR),
    Permanent::new(PLAINS),
    Permanent::new(PLAINS),
    Permanent::new(PLAINS),
    Permanent::new(PLAINS),
    Permanent::new(PLAINS),
];

/// The black seat's permanents with four untapped Swamps, enough for Snuff Out's mana cost:
/// 7 in all.
const BLACK_READY: &[Permanent] = &[
    Permanent::new(BLOOD_ARTIST),
    Permanent::new(DRUDGE_SKELETONS),
    Permanent::new(NULL_ROD),
    Permanent::new(SWAMP),
    Permanent::new(SWAMP),
    Permanent::new(SWAMP),
    Permanent::new(SWAMP),
];

pub(super) const WHITE_HAND: &[&str] = &[SWORDS_TO_PLOWSHARES, OUST, PLAINS];
pub(super) const BLUE_HAND: &[&str] = &[COUNTERSPELL, BRAINSTORM, ISLAND];
pub(super) const GREEN_HAND: &[&str] = &[GIANT_GROWTH, NATURALIZE, FOREST];
pub(super) const BLACK_HAND: &[&str] = &[FATAL_PUSH, SNUFF_OUT, SWAMP];

/// A table of `seats` seats at turn `turn`, in the first seat's precombat main phase.
const fn pod(name: &'static str, seats: u8, turn: u16) -> Scenario {
    Scenario::new(name)
        .seats(seats)
        .format(GameFormat::Commander)
        .at(turn, P0, TurnStep::PrecombatMain)
}

/// The first three seats of every table: white and green with their commanders on the
/// battlefield, blue with Urza in the command zone after two casts. Life, tax and commander
/// damage differ by seat, and each has been dealt damage by the commander of the seat before.
const fn three(name: &'static str, seats: u8, turn: u16) -> Scenario {
    pod(name, seats, turn)
        .commander(P0, ADELINE_RESPLENDENT_CATHAR)
        .permanents(P0, WHITE)
        .hand(P0, WHITE_HAND)
        .commander_casts(P0, 1)
        .life(P0, 31)
        .commander_damage(P0, P2, 6)
        .command_zone(P1, &[URZA_LORD_HIGH_ARTIFICER])
        .permanents(P1, BLUE)
        .hand(P1, BLUE_HAND)
        .commander_casts(P1, 2)
        .life(P1, 24)
        .commander_damage(P1, P0, 9)
        .commander(P2, REKI_THE_HISTORY_OF_KAMIGAWA)
        .permanents(P2, GREEN)
        .hand(P2, GREEN_HAND)
        .commander_casts(P2, 1)
        .life(P2, 18)
        .commander_damage(P2, P1, 4)
}

/// The black seat with its commander in the command zone after three casts.
#[allow(clippy::large_types_passed_by_value)] // a `Scenario` is a `Copy` value, built by value
const fn black(
    scenario: Scenario,
    seat: Seat,
    life: i16,
    damage_from: Seat,
    damage: u8,
) -> Scenario {
    scenario
        .command_zone(seat, &[GRISELBRAND])
        .permanents(seat, BLACK)
        .hand(seat, BLACK_HAND)
        .commander_casts(seat, 3)
        .life(seat, life)
        .commander_damage(seat, damage_from, damage)
}

/// Three of four players pay for the third seat's join forces: that seat five mana, the fourth four
/// and the second three. The first seat has no land, so it is never asked and only watches the
/// total rise.
const JOIN_FORCES: Scenario = pod("join-forces-4-pay", 4, 10)
    .at(10, P2, TurnStep::PrecombatMain)
    .command_zone(P0, &[ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[REKI_THE_HISTORY_OF_KAMIGAWA])
    .command_zone(P3, &[GRISELBRAND])
    .battlefield(P2, &[PLAINS; 6])
    .hand(P2, &[ALLIANCE_OF_ARMS, ISLAND])
    .battlefield(P3, &[FOREST; 4])
    .hand(P0, &[SWAMP])
    .battlefield(P1, &[ISLAND; 3]);

/// Mid-game Commander boards for the multiplayer table.
pub(super) const COMMANDER: &[Scenario] = &[
    // The controller must pick an opponent. On a phone the second opponent is on
    // another page, so the chooser must stay open across a page change.
    pod("choose-opponent", 3, 7)
        .command_zone(P0, &[GRISELBRAND])
        .command_zone(P1, &[URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[NYXATHID, SWAMP])
        .hand(P1, &[ISLAND])
        .hand(P2, &[FOREST, FOREST])
        .actions(&[Action::cast(P0, NYXATHID)]),
    // Both seats can inspect the opposing pair even as the active player casts
    // their own commanders. Gut uses the ability while Clan Crafter stays in play.
    pod("commander-background", 2, 7)
        .command_zone(P0, &[GUT_TRUE_SOUL_ZEALOT, CLAN_CRAFTER])
        .command_zone(P1, &[GUT_TRUE_SOUL_ZEALOT, CLAN_CRAFTER])
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                LEONIN_SCIMITAR,
            ],
        )
        .library(P0, &[MOUNTAIN, ISLAND])
        .actions(&[
            Action::cast(P0, GUT_TRUE_SOUL_ZEALOT),
            Action::Resolve,
            Action::cast(P0, CLAN_CRAFTER),
            Action::Resolve,
            Action::activate_granted(P0, GUT_TRUE_SOUL_ZEALOT, 0),
            Action::Resolve,
        ]),
    // The thief pays for Gut's ability. Removing the Background in response
    // removes the grant while the ability on the stack still draws for the thief.
    pod("commander-background-stolen", 3, 7)
        .command_zone(P0, &[URZA_LORD_HIGH_ARTIFICER])
        .commander(P1, GUT_TRUE_SOUL_ZEALOT)
        .command_zone(P2, &[REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                LEONIN_SCIMITAR,
            ],
        )
        .battlefield(P1, &[GUT_TRUE_SOUL_ZEALOT, CLAN_CRAFTER])
        .battlefield(P2, &[FOREST; 2])
        .hand(P0, &[CONTROL_MAGIC])
        .hand(P2, &[NATURALIZE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            Action::cast(P0, CONTROL_MAGIC),
            choose(P0, DecisionKind::Target, GUT_TRUE_SOUL_ZEALOT),
            Action::Resolve,
            Action::activate_granted(P0, GUT_TRUE_SOUL_ZEALOT, 0),
            Action::cast(P2, NATURALIZE),
            choose(P2, DecisionKind::Target, CLAN_CRAFTER),
            Action::Resolve,
            Action::Resolve,
        ]),
    // Three seats, turn 7: the first seat's turn comes round again.
    three("commander-pod-3", 3, 7).commander_damage(P1, P2, 5),
    // Four seats, turn 9: the black seat's Griselbrand is in the command zone.
    black(three("commander-pod-4", 4, 9), P3, 40, P1, 12),
    // The four seats of turn 9 with the first seat dealt damage by two commanders besides
    // Reki's 6: Urza's 16 is past the client's warning tint, and Griselbrand's 3 is not.
    black(three("commander-pod-4-damage", 4, 9), P3, 40, P1, 12)
        .commander_damage(P0, P1, 16)
        .commander_damage(P0, P3, 3),
    // The same four seats a turn later, in the blue seat's precombat main phase. The black seat
    // aims Blood Artist's trigger at the first seat (Kalonian Hydra, put on the battlefield
    // without its counters, dies at once) and casts Fatal Push at the first seat's Soul Warden,
    // whose death triggers Blood Artist again. Then the blue seat attacks the first seat with
    // Snapcaster Mage, so the first seat sees one opponent act against them and then another.
    black(three("commander-pod-4-attack", 4, 10), P3, 40, P1, 12)
        .at(10, P1, TurnStep::PrecombatMain)
        .actions(&[
            Action::answer(P3, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P3, FATAL_PUSH),
            choose(P3, DecisionKind::Target, SOUL_WARDEN),
            Action::answer(P3, DecisionKind::Target, Pick::Player { player: P0 }),
            choose(P1, DecisionKind::Attacker, SNAPCASTER_MAGE),
            Action::answer(P1, DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        ]),
    // The same four seats on turn 9, in the first seat's postcombat main phase so that no attack
    // comes between, with Adeline in the command zone after one cast. The black seat first aims
    // Blood Artist's trigger (for Kalonian Hydra, which dies at once) at the first seat. The
    // first seat casts Adeline for {1}{W}{W} and a tax of {2}, and once she has resolved the
    // black seat destroys her with Snuff Out, so the first seat is asked whether to move her to
    // the command zone.
    black(three("commander-pod-4-command", 4, 9), P3, 40, P1, 12)
        .at(9, P0, TurnStep::PostcombatMain)
        .command_zone(P0, &[ADELINE_RESPLENDENT_CATHAR])
        .permanents(P0, WHITE_WAITING)
        .permanents(P3, BLACK_READY)
        .actions(&[
            Action::answer(P3, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P0, ADELINE_RESPLENDENT_CATHAR),
            Action::Resolve,
            Action::cast(P3, SNUFF_OUT),
            choose(P3, DecisionKind::Target, ADELINE_RESPLENDENT_CATHAR),
            Action::Resolve,
        ]),
    // The same four seats at the same turn, but the blue seat attacks two players at once:
    // Snapcaster Mage attacks the first seat and Lord of Atlantis the green seat. The green
    // seat declares its blockers first, then the first seat, who can block only Snapcaster
    // Mage (CR 802.4a).
    black(three("commander-pod-4-split-attack", 4, 10), P3, 40, P1, 12)
        .at(10, P1, TurnStep::PrecombatMain)
        .actions(&[
            Action::answer(P3, DecisionKind::Target, Pick::Player { player: P0 }),
            choose(P1, DecisionKind::Attacker, SNAPCASTER_MAGE),
            Action::answer(P1, DecisionKind::AttackTarget, Pick::Player { player: P0 }),
            choose(P1, DecisionKind::Attacker, LORD_OF_ATLANTIS),
            Action::answer(P1, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
        ]),
    // The four seats of turn 9, where the first seat attacks two players at once: Knight of
    // Grace attacks the blue seat and Soul Warden the green seat, and Adeline makes a token
    // attacking each opponent. Both attacked players block, one after the other in turn
    // order: the blue seat blocks Knight of Grace with Lord of Atlantis, then the green seat
    // blocks Soul Warden with Tarmogoyf. Only the token attacking the blue seat asks where to
    // attack, because it may attack Narset, a planeswalker that seat controls (CR 506.2); the
    // token attacking the green seat has no other legal target and is not asked.
    black(three("commander-pod-4-blocked", 4, 9), P3, 40, P1, 12).actions(&[
        choose(P0, DecisionKind::Attacker, KNIGHT_OF_GRACE),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        choose(P0, DecisionKind::Attacker, SOUL_WARDEN),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        choose(P1, DecisionKind::Blocker, LORD_OF_ATLANTIS),
        choose(P1, DecisionKind::BlockTarget, KNIGHT_OF_GRACE),
        Action::answer(P1, DecisionKind::Blocker, Pick::Done),
        choose(P2, DecisionKind::Blocker, TARMOGOYF),
        choose(P2, DecisionKind::BlockTarget, SOUL_WARDEN),
        Action::answer(P2, DecisionKind::Blocker, Pick::Done),
    ]),
    // Muddle copies the Bears and attacks the green seat. The two copies enter together,
    // one attacking Narset and one attacking the black seat. Only those copies leave at
    // end of combat. The green seat can respond to either trigger.
    pod("commander-pod-myriad", 4, 9)
        .command_zone(P0, &[ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[REKI_THE_HISTORY_OF_KAMIGAWA])
        .command_zone(P2, &[URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P3, &[GRISELBRAND])
        .battlefield(P0, &[MUDDLE_THE_EVER_CHANGING, SWAMP])
        .permanents(P0, &[Permanent::new(GRIZZLY_BEARS).tapped()])
        .hand(P0, &[DARK_RITUAL, SWAMP])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P2, &[NARSET_PARTER_OF_VEILS])
        .actions(&[
            Action::cast(P0, DARK_RITUAL),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
            choose(P0, DecisionKind::Attacker, GRIZZLY_BEARS),
            Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            choose(P0, DecisionKind::AttackTarget, NARSET_PARTER_OF_VEILS),
        ]),
    // The second seat, the last to be asked, still has to answer.
    JOIN_FORCES.actions(&[
        Action::cast(P2, ALLIANCE_OF_ARMS),
        Action::Resolve,
        Action::answer(P2, DecisionKind::Mode, Pick::Number { n: 5 }),
        Action::answer(P3, DecisionKind::Mode, Pick::Number { n: 4 }),
    ]),
    JOIN_FORCES.titled("join-forces-4").actions(&[
        Action::cast(P2, ALLIANCE_OF_ARMS),
        Action::Resolve,
        Action::answer(P2, DecisionKind::Mode, Pick::Number { n: 5 }),
        Action::answer(P3, DecisionKind::Mode, Pick::Number { n: 4 }),
        Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 3 }),
    ]),
    // Six seats, turn 13: a second blue seat and a second black seat join. The last seat has
    // been dealt 21 combat damage by Adeline, so it loses at the game's first state-based check
    // (CR 704.6c) and has left the game by the time the first seat has priority.
    black(three("commander-pod-6", 6, 13), P3, 37, P1, 12)
        .command_zone(P4, &[URZA_LORD_HIGH_ARTIFICER])
        .permanents(P4, BLUE)
        .hand(P4, BLUE_HAND)
        .commander_casts(P4, 4)
        .life(P4, 22)
        .commander_damage(P4, P3, 7)
        .commander(P5, GRISELBRAND)
        .permanents(P5, BLACK_LED)
        .hand(P5, BLACK_HAND)
        .commander_casts(P5, 1)
        .life(P5, 19)
        .commander_damage(P5, P0, 21),
    // The phone starts on the first opponent's board. The second opponent's permanent
    // also offers its abilities when the active player switches boards.
    three("commander-shared-ability", 3, 7)
        .battlefield(P1, &[LETHAL_VAPORS, ISLAND])
        .battlefield(P2, &[FLAILING_MANTICORE, FOREST]),
    // Only the player who activates the ability may see and choose the card to discard.
    Scenario::new("shared-ability-discard")
        .at(5, P0, TurnStep::PrecombatMain)
        .hand(P0, &[PLAINS, ISLAND])
        .battlefield(P1, &[OONAS_PROWLER])
        .hand(P1, &[BRAINSTORM])
        .actions(&[Action::activate(P0, OONAS_PROWLER, 0)]),
    DOCTOR_COMPANIONS.pregame(P0),
    // The opponent can counter the red commander. Returning her to the command zone puts the
    // extra cost on her card while her Doctor is still available at its printed cost.
    DOCTOR_COMPANIONS
        .titled("doctor-companion-tax")
        .at(1, P0, TurnStep::PrecombatMain)
        .commander_color(P0, Colors::RED)
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[BRAINSTORM])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BLUE_ELEMENTAL_BLAST])
        .actions(&[
            Action::cast(P0, CLARA_OSWALD),
            Action::cast(P1, BLUE_ELEMENTAL_BLAST),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        ]),
];
