//! "Prevent all combat damage that would be dealt to players this turn"
//! ([`vellum_card::effect::build::prevent_combat_to_players`]) and "Prevent all damage that would be
//! dealt to you this turn by a source of your choice"
//! ([`vellum_card::effect::build::prevent_all_from_chosen_source`]).

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{GameFormat, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Counters, ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

pub const FESTIVITIES: &str = names::COMMENCEMENT_OF_FESTIVITIES;
pub const SURVEILLANCE: &str = names::CONSULATE_SURVEILLANCE;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const ANGEL: &str = names::SERRA_ANGEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const SIGN: &str = names::SIGN_IN_BLOOD;
const SHOCK: &str = names::SHOCK;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const FANATIC: &str = names::MOGG_FANATIC;
const BALLISTA: &str = names::WALKING_BALLISTA;
const ELVES: &str = names::LLANOWAR_ELVES;
const BOGLE: &str = names::SLIPPERY_BOGLE;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const WALKER: &str = props::PLANESWALKER.card;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const LIBRARY: [&str; 3] = [names::ISLAND; 3];

/// The ability of Consulate Surveillance that costs two energy, after its enters trigger.
const PREVENT: u8 = 1;
const FOUR_ENERGY: &[Counters] = &[Counters {
    kind: CounterKind::Energy,
    count: 4,
}];

/// Each player has a shield until the turn ends, whoever cast the spell. Permanents have none.
pub const COMBAT_TO_PLAYERS: &[Scenario] = &[
    Scenario::new("Commencement of Festivities stops trample damage but not the blocker's death")
        .interaction(&[DREADMAW])
        .battlefield(P0, &[FOREST, FOREST, DREADMAW])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[FESTIVITIES])
        .actions(&[
            ME.casts(FESTIVITIES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DREADMAW),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Commencement of Festivities lasts through a second combat phase")
        .interaction(&[ASSAULT, ANGEL])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ANGEL,
            ],
        )
        .hand(P0, &[FESTIVITIES, ASSAULT])
        .actions(&[
            ME.casts(FESTIVITIES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Commencement of Festivities leaves a planeswalker to be damaged")
        .battlefield(P0, &[FOREST, FOREST, BEARS])
        .battlefield(P1, &[WALKER])
        .hand(P0, &[FESTIVITIES])
        .actions(&[
            ME.casts(FESTIVITIES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has_loyalty(WALKER, 1),
        ]),
    // Two from the instant's damage and two from the sorcery's loss of life.
    Scenario::new("Commencement of Festivities allows noncombat damage and loss of life")
        .interaction(&[SHOCK, SIGN])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[FESTIVITIES, SHOCK, SIGN])
        .library(P1, &LIBRARY)
        .actions(&[
            ME.casts(FESTIVITIES),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.casts(SIGN),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Commencement of Festivities ends with the turn")
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[FESTIVITIES])
        .library(P0, &LIBRARY)
        .library(P1, &LIBRARY)
        .actions(&[
            ME.casts(FESTIVITIES),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
];

/// The chosen source is one object ([CR 609.7a]). The player who is protected keeps two energy, so
/// that each game asks them before the damage is dealt.
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub const ALL_FROM_CHOSEN: &[Scenario] = &[
    // Both attack, so the game is the same whichever of the two was chosen.
    Scenario::new("Consulate Surveillance stops one of two sources with the same name")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .battlefield(P1, &[BEARS, BEARS])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.activates(SURVEILLANCE, PREVENT),
            ME.player_counters(CounterKind::Energy, 2),
            Resolve,
            ME.picks(BEARS),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
        ]),
    Scenario::new("Consulate Surveillance stops each hit of its source to you, not to a creature")
        .interaction(&[BALLISTA, ELVES])
        .battlefield(P0, &[SURVEILLANCE, ELVES])
        .player_counters(P0, FOUR_ENERGY)
        .permanents(
            P1,
            &[Permanent::new(BALLISTA).counters(CounterKind::PlusOne, 4)],
        )
        .actions(&[
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.picks(BALLISTA),
            ME.passes(),
            THEM.activates(BALLISTA, 2),
            THEM.targets_player(ME),
            Resolve,
            ME.passes(),
            THEM.activates(BALLISTA, 2),
            THEM.targets_player(ME),
            Resolve,
            ME.passes(),
            THEM.activates(BALLISTA, 2),
            THEM.targets(ELVES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has(Zone::Graveyard, ELVES, 1),
            ME.life(20),
        ]),
    // It was sacrificed as a cost, and is the source of the damage all the same.
    Scenario::new("Consulate Surveillance stops a source that was sacrificed to deal its damage")
        .interaction(&[FANATIC])
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .battlefield(P1, &[FANATIC])
        .actions(&[
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.picks(FANATIC),
            ME.passes(),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            THEM.has(Zone::Graveyard, FANATIC, 1),
            ME.life(20),
        ]),
    // The active player sacrifices first. Both replay engines then give the
    // defending player the opportunity to respond to that activation.
    Scenario::new("Consulate Surveillance can choose Mogg Fanatic after it was sacrificed")
        .interaction(&[FANATIC])
        .battlefield(P1, &[SURVEILLANCE])
        .player_counters(P1, FOUR_ENERGY)
        .battlefield(P0, &[FANATIC])
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            THEM.activates(SURVEILLANCE, PREVENT),
            Resolve,
            THEM.picks(FANATIC),
            Resolve,
            ME.has(Zone::Graveyard, FANATIC, 1),
            THEM.life(20),
        ]),
    Scenario::new("Consulate Surveillance can choose a sacrificed token that ceased to exist")
        .interaction(&[FANATIC])
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .library(P1, &[FANATIC])
        .permanents(P1, &[Permanent::token(FANATIC)])
        .actions(&[
            ME.passes(),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            THEM.has(Zone::Graveyard, FANATIC, 0),
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            // The token is the only departed source.
            ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 1 }),
            Resolve,
            ME.life(20),
        ]),
    Scenario::new(
        "Consulate Surveillance can choose the new Sorcerer while the old one's ability waits",
    )
    .interaction(&[SORCERER, CLOUDSHIFT])
    .battlefield(P0, &[SURVEILLANCE])
    .player_counters(P0, FOUR_ENERGY)
    .battlefield(P1, &[SORCERER, names::PLAINS])
    .hand(P1, &[CLOUDSHIFT])
    .actions(&[
        ME.passes(),
        THEM.activates(SORCERER, 0),
        THEM.targets_player(ME),
        THEM.casts(CLOUDSHIFT),
        Resolve,
        ME.activates(SURVEILLANCE, PREVENT),
        Resolve,
        // The enchantment, the land and both incarnations of the Sorcerer.
        ME.deciding(DecisionKind::ChooseObject, 4),
        ME.picks(SORCERER),
        Resolve,
        ME.life(19),
    ]),
    Scenario::new("Consulate Surveillance can choose a commander in the command zone")
        .format(GameFormat::Commander)
        .interaction(&[
            names::ADELINE_RESPLENDENT_CATHAR,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .actions(&[
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.picks(names::REKI_THE_HISTORY_OF_KAMIGAWA),
            ME.player_counters(CounterKind::Energy, 2),
        ]),
    Scenario::new("Consulate Surveillance can choose the Sorcerer after it returned to hand")
        .interaction(&[SORCERER, names::UNSUMMON])
        .battlefield(P0, &[SURVEILLANCE, names::ISLAND])
        .player_counters(P0, FOUR_ENERGY)
        .hand(P0, &[names::UNSUMMON])
        .battlefield(P1, &[SORCERER])
        .actions(&[
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            ME.casts(names::UNSUMMON),
            Resolve,
            THEM.has(Zone::Hand, SORCERER, 1),
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            // The source of the waiting ability, without offering a card in hand.
            ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 1 }),
            Resolve,
            ME.life(20),
        ]),
    Scenario::new("Consulate Surveillance does not know its source once that was blinked")
        .interaction(&[FANATIC, CLOUDSHIFT])
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .battlefield(P1, &[FANATIC, names::PLAINS])
        .hand(P1, &[CLOUDSHIFT])
        .actions(&[
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.picks(FANATIC),
            ME.passes(),
            THEM.casts(CLOUDSHIFT),
            Resolve,
            ME.passes(),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.life(19),
        ]),
    // A source is chosen and not targeted, so hexproof doesn't matter.
    Scenario::new("Consulate Surveillance can choose a creature with hexproof")
        .interaction(&[BOGLE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .battlefield(P1, &[BOGLE])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.picks(BOGLE),
            ME.passes(),
            THEM.attacks_with(BOGLE),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    Scenario::new("Consulate Surveillance's prevention ends with the turn")
        .interaction(&[SORCERER])
        .battlefield(P0, &[SURVEILLANCE])
        .player_counters(P0, FOUR_ENERGY)
        .battlefield(P1, &[SORCERER])
        .library(P0, &LIBRARY)
        .library(P1, &LIBRARY)
        .actions(&[
            ME.activates(SURVEILLANCE, PREVENT),
            Resolve,
            ME.picks(SORCERER),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
        ]),
];
