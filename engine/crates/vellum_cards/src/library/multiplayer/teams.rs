//! Games between teams, P0 and P1 against P2 and P3 ([CR 808]). The players have separate turns
//! and life totals, as in Team Commander, except where a scenario says otherwise.
//!
//! [CR 808]: https://yawgatog.com/resources/magic-rules/#R808

use vellum_card_shared::props::Prop;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, P3, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, TeamHands, TeamRules, advance_to, team_wins};

use crate::names;
use crate::tokens::WARRIOR_TOKEN;

const SIZZLE: &str = names::SIZZLE;

const PAIRS: TeamRules = TeamRules {
    of_seat: [0, 0, 1, 1, 0, 0],
    shared_turns: false,
    shared_totals: false,
    leaders: [false; 6],
    hands: TeamHands::All,
    first_team_skips_draw: false,
    deploy_creatures: false,
};

const fn sizzle(name: &'static str, teams: TeamRules) -> Scenario {
    Scenario::new(name)
        .seats(4)
        .teams(teams)
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SIZZLE])
        .battlefield(P0, &[names::MOUNTAIN; 3])
}

const fn life(player: vellum_engine::Seat, life: i16) -> Action {
    Action::assert(Assertion::Life { player, life })
}

/// "Each opponent" leaves out the caster's teammate ([CR 102.3]).
///
/// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
pub const SIZZLE_SPARES_A_TEAMMATE: &[Scenario] = &[
    sizzle("Sizzle damages each opponent and not the teammate", PAIRS).actions(&[
        Player(P0).casts(SIZZLE),
        Resolve,
        life(P0, 20),
        life(P1, 20),
        life(P2, 17),
        life(P3, 17),
    ]),
    // CR 104.2c: "Each player on the winning team wins the game, even if one or more of those
    // players had previously lost that game."
    sizzle(
        "Sizzle wins the game for a teammate who has already lost",
        PAIRS,
    )
    .life(P1, 0)
    .life(P2, 3)
    .life(P3, 3)
    .actions(&[Player(P0).casts(SIZZLE), Resolve, team_wins(Player(P1))]),
    sizzle(
        "Sizzle spares the teammate where teams share turns",
        TeamRules {
            shared_turns: true,
            ..PAIRS
        },
    )
    .actions(&[
        Player(P0).casts(SIZZLE),
        Resolve,
        life(P1, 20),
        life(P2, 17),
        life(P3, 17),
    ]),
];

const WARRIOR: &str = names::ELVISH_WARRIOR;
/// A 3/3 that takes two 2/3 creatures' damage together to destroy.
const COURSER: &str = names::CENTAUR_COURSER;

const fn paired(name: &'static str) -> Scenario {
    Scenario::new(name)
        .seats(4)
        .teams(PAIRS)
        .at(1, P0, TurnStep::PrecombatMain)
        .library(P0, &[names::ISLAND; 5])
        .library(P1, &[names::ISLAND; 5])
}

const fn attack_p2(player: vellum_engine::Seat) -> Action {
    Player(player).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 })
}

/// "Warriors your team controls": a static ability reaches a teammate's permanents
/// ([CR 102.4](https://yawgatog.com/resources/magic-rules/#R1024)).
pub const RUSHBLADE_COMMANDER_HASTES_A_TEAMMATE: &[Scenario] =
    &[
        paired("Rushblade Commander gives a teammate's Warrior haste")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::RUSHBLADE_COMMANDER])
            .battlefield(P1, &[names::FOREST, names::FOREST])
            .hand(P1, &[WARRIOR])
            .actions(&[
                Player(P1).casts(WARRIOR),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(WARRIOR),
                attack_p2(P1),
                advance_to(2, TurnStep::PostcombatMain),
                life(P2, 18),
            ]),
    ];

pub const DECORATED_CHAMPION_SEES_A_TEAMMATE: &[Scenario] =
    &[
        paired("Decorated Champion grows as a teammate's Warrior enters")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::DECORATED_CHAMPION])
            .battlefield(P1, &[names::FOREST, names::FOREST])
            .hand(P1, &[WARRIOR])
            .actions(&[
                Player(P1).casts(WARRIOR),
                Resolve,
                Resolve,
                Player(P0).pt(names::DECORATED_CHAMPION, 3, 3),
            ]),
    ];

pub const COMBO_ATTACK_TAKES_A_TEAMMATES_CREATURE: &[Scenario] =
    &[
        paired("Combo Attack has a teammate's creature deal damage beside your own")
            .interaction(&[names::CENTAUR_COURSER])
            .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST, WARRIOR])
            .battlefield(P1, &[WARRIOR])
            .battlefield(P2, &[COURSER])
            .hand(P0, &[names::COMBO_ATTACK])
            .actions(&[
                Player(P0).casts(names::COMBO_ATTACK),
                Player(P0).targets(WARRIOR),
                Player(P0).targets(COURSER),
                Resolve,
                Player(P2).controls(COURSER, 0),
            ]),
    ];

pub const REGNA_COUNTS_A_TEAMMATES_LIFE: &[Scenario] =
    &[
        paired("Regna makes Warriors when only a teammate gained life")
            .interaction(&[names::SCOURED_BARRENS])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::REGNA_THE_REDEEMER])
            .hand(P1, &[names::SCOURED_BARRENS])
            .actions(&[
                Player(P1).plays(names::SCOURED_BARRENS),
                Resolve,
                life(P0, 20),
                life(P1, 21),
                advance_to(2, TurnStep::End),
                Resolve,
                Player(P0).controls(WARRIOR_TOKEN, 2),
            ]),
    ];

pub const AURORA_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR: &[Scenario] = &[
    paired("Aurora Champion taps a creature when only a teammate has another Warrior")
        .battlefield(P0, &[names::AURORA_CHAMPION])
        .battlefield(P1, &[WARRIOR])
        .battlefield(P2, &[Prop::Vanilla])
        .life(P3, 30)
        .actions(&[
            Player(P0).attacks_with(names::AURORA_CHAMPION),
            attack_p2(P0),
            Player(P0).targets(Prop::Vanilla),
            Resolve,
            Player(P2).tapped(Prop::Vanilla, 1),
        ]),
    paired("Aurora Champion taps a creature beside a Warrior of its controller's own")
        .battlefield(P0, &[names::AURORA_CHAMPION, WARRIOR])
        .battlefield(P2, &[Prop::Vanilla])
        .actions(&[
            Player(P0).attacks_with(names::AURORA_CHAMPION),
            attack_p2(P0),
            Player(P0).done_attacking(),
            Player(P0).targets(Prop::Vanilla),
            Resolve,
            Player(P2).tapped(Prop::Vanilla, 1),
        ]),
];

pub const AZRA_BLADESEEKER_OFFERS_BOTH_TEAMMATES: &[Scenario] =
    &[
        paired("Azra Bladeseeker draws only for the teammate who discarded")
            .battlefield(P0, &[names::MOUNTAIN; 3])
            .hand(P0, &[names::AZRA_BLADESEEKER, names::PLAINS])
            .hand(P1, &[names::SWAMP])
            .actions(&[
                Player(P0).casts(names::AZRA_BLADESEEKER),
                Resolve,
                Resolve,
                Player(P0).no(),
                Player(P1).yes(),
                Player(P0).has(Zone::Hand, names::PLAINS, 1),
                Player(P0).has(Zone::Hand, names::ISLAND, 0),
                Player(P1).has(Zone::Graveyard, names::SWAMP, 1),
                Player(P1).has(Zone::Hand, names::ISLAND, 1),
            ]),
    ];

pub const PIR_ADDS_A_COUNTER_FOR_A_TEAMMATE: &[Scenario] =
    &[paired("Pir adds a counter to a teammate's permanent")
        .interaction(&[names::DECORATED_CHAMPION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::PIR_IMAGINATIVE_RASCAL])
        .battlefield(
            P1,
            &[names::DECORATED_CHAMPION, names::FOREST, names::FOREST],
        )
        .hand(P1, &[WARRIOR])
        .actions(&[
            Player(P1).casts(WARRIOR),
            Resolve,
            Resolve,
            Player(P1).pt(names::DECORATED_CHAMPION, 4, 4),
        ])];

pub const BULL_RUSH_BRUISER_COUNTS_A_TEAMMATES_WARRIOR: &[Scenario] =
    &[
        paired("Bull-Rush Bruiser strikes first when only a teammate has another Warrior")
            .interaction(&[names::CENTAUR_COURSER])
            .life(P3, 30)
            .battlefield(P0, &[names::BULL_RUSH_BRUISER])
            .battlefield(P1, &[WARRIOR])
            .battlefield(P2, &[COURSER])
            .actions(&[
                Player(P0).attacks_with(names::BULL_RUSH_BRUISER),
                attack_p2(P0),
                Resolve,
                Player(P0).passes(),
                Player(P2).chooses(DecisionKind::Blocker, COURSER),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P0).controls(names::BULL_RUSH_BRUISER, 1),
                Player(P2).controls(COURSER, 0),
            ]),
    ];

pub const SICKLE_DANCER_COUNTS_A_TEAMMATES_WARRIOR: &[Scenario] =
    &[
        paired("Sickle Dancer grows when only a teammate has another Warrior")
            .battlefield(P0, &[names::SICKLE_DANCER])
            .battlefield(P1, &[WARRIOR])
            .actions(&[
                Player(P0).attacks_with(names::SICKLE_DANCER),
                attack_p2(P0),
                Resolve,
                Player(P0).pt(names::SICKLE_DANCER, 4, 3),
            ]),
    ];

pub const DWARVEN_LIGHTSMITH_PUMPS_A_TEAMMATE: &[Scenario] =
    &[paired("Dwarven Lightsmith pumps a teammate's creature")
        .battlefield(P0, &[names::PLAINS; 6])
        .battlefield(P1, &[Prop::Vanilla])
        .hand(P0, &[names::DWARVEN_LIGHTSMITH])
        .actions(&[
            Player(P0).casts(names::DWARVEN_LIGHTSMITH),
            Resolve,
            Resolve,
            Player(P1).pt(Prop::Vanilla, 3, 2),
        ])];

pub const KHORVATH_BRIGHTFLAME_HASTES_A_TEAMMATE: &[Scenario] =
    &[
        paired("Khorvath Brightflame gives a teammate's Knight haste")
            .interaction(&[names::WHITE_KNIGHT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::KHORVATH_BRIGHTFLAME])
            .battlefield(P1, &[names::PLAINS, names::PLAINS])
            .hand(P1, &[names::WHITE_KNIGHT])
            .actions(&[
                Player(P1).casts(names::WHITE_KNIGHT),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(names::WHITE_KNIGHT),
                attack_p2(P1),
                advance_to(2, TurnStep::PostcombatMain),
                life(P2, 18),
            ]),
    ];

pub const SYLVIA_BRIGHTSPEAR_STRIKES_FOR_A_TEAMMATE: &[Scenario] =
    &[
        paired("Sylvia Brightspear gives a teammate's Dragon double strike")
            .interaction(&[names::SHIVAN_DRAGON])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::SYLVIA_BRIGHTSPEAR])
            .battlefield(P1, &[names::SHIVAN_DRAGON])
            .actions(&[
                Player(P1).attacks_with(names::SHIVAN_DRAGON),
                attack_p2(P1),
                advance_to(2, TurnStep::PostcombatMain),
                life(P2, 10),
            ]),
    ];

pub const NIMBUS_CHAMPION_COUNTS_A_TEAMMATES_WARRIOR: &[Scenario] =
    &[paired("Nimbus Champion counts a teammate's Warrior")
        .battlefield(P0, &[names::NIMBUS_CHAMPION])
        .battlefield(P1, &[WARRIOR])
        .battlefield(P2, &[Prop::Vanilla])
        .actions(&[
            Player(P0).attacks_with(names::NIMBUS_CHAMPION),
            attack_p2(P0),
            Player(P0).targets(Prop::Vanilla),
            Resolve,
            Player(P0).yes(),
            Player(P2).has(Zone::Hand, Prop::Vanilla, 1),
        ])];

pub const THRASHER_BRUTE_SEES_A_TEAMMATE: &[Scenario] =
    &[
        paired("Thrasher Brute drains as a teammate's Warrior enters")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::THRASHER_BRUTE])
            .battlefield(P1, &[names::FOREST, names::FOREST])
            .hand(P1, &[WARRIOR])
            .actions(&[
                Player(P1).casts(WARRIOR),
                Resolve,
                Player(P0).targets_player(Player(P2)),
                Resolve,
                life(P2, 19),
            ]),
    ];

/// Each teammate gets one token copy, an opponent gets none, and the copy is a token, so it
/// gives its controller's teammates nothing.
pub const IMPERIAL_MASK_COPIES_ITSELF_FOR_A_TEAMMATE: &[Scenario] =
    &[
        paired("Imperial Mask gives a teammate one copy, which copies nothing")
            .battlefield(P0, &[names::PLAINS; 5])
            .hand(P0, &[names::IMPERIAL_MASK])
            .actions(&[
                Player(P0).casts(names::IMPERIAL_MASK),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                Player(P0).controls(names::IMPERIAL_MASK, 1),
                Player(P1).controls(names::IMPERIAL_MASK, 1),
                Player(P2).controls(names::IMPERIAL_MASK, 0),
                Player(P3).controls(names::IMPERIAL_MASK, 0),
            ]),
    ];
