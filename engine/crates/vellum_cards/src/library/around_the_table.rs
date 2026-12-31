//! Effects that depend on who sits where or on several players' choices: permanents that go around
//! the table ([`vellum_card::ChoiceEffect::RotateNonlands`]), "the opponent to your left"
//! ([`vellum_card::Players::NextSeated`]), a different player chosen for each instruction
//! ([`vellum_card::JointChoice::DistinctPlayers`]), an opponent's choice limited by the power you
//! chose ([`vellum_card::JointChoice::NoStrongerThanYours`]), a balance of hands before creatures
//! ([`vellum_card::JointChoice::BalanceDiscardingFirst`]) and an instruction repeated for each
//! opponent.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, P3, Permanent, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use crate::names;

const AMINATOU: &str = names::AMINATOU_THE_FATESHIFTER;
const BALOR: &str = names::BALOR;
const BRAWL: &str = names::BARROOM_BRAWL;
const GRENZO: &str = names::GRENZOS_REBUTTAL;
const GLUNTCH: &str = names::GLUNTCH_THE_BESTOWER;
const MAGUS: &str = names::MAGUS_OF_THE_BALANCE;
const ORDER: &str = names::ORDER_OF_SUCCESSION;
const SUNBURST: &str = names::SCULPTED_SUNBURST;
const SIVRISS: &str = names::SIVRISS_NIGHTMARE_SPEAKER;
const SOL_RING: &str = vellum_card_shared::props::Prop::Artifact;

const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const THOPTER: &str = names::ORNITHOPTER;
const WARLEADER: &str = names::SKOPHOS_WARLEADER;
const PRIEST: &str = names::SLAUGHTER_PRIEST_OF_MOGIS;
const MERCHANT: &str = names::SKULLPORT_MERCHANT;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const TREASURE: &str = "Treasure Token";

const YOU: Player = Player(P0);
const LEFT: Player = Player(P1);
const RIGHT: Player = Player(P2);

/// Three players on the turn of the first. The second sits to the first's left and the third to the
/// first's right.
const TABLE: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[names::PLAINS; 9])
    .library(P1, &[names::ISLAND; 9])
    .library(P2, &[names::FOREST; 9]);

const fn loyal(card: &'static str, loyalty: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::Loyalty, loyalty)
}

const fn mode(n: u8) -> Action {
    YOU.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
}

const fn concedes(player: Player) -> Action {
    Action::Concede {
        player: player.seat(),
    }
}

/// Aminatou with one loyalty more than its last ability costs, and a creature and a land for
/// each player.
const ROUND: Scenario = TABLE
    .permanents(P0, &[loyal(AMINATOU, 7)])
    .battlefield(P0, &[BEARS, names::PLAINS])
    .battlefield(P1, &[GIANT, names::ISLAND])
    .battlefield(P2, &[SAMBAR, names::FOREST]);

/// Every permanent but lands and Aminatou itself moves one seat, all at once, for good.
const ROTATED: &[Scenario] = &[
    ROUND
        .titled("Aminatou's left gives each player what the player to their left controls")
        .actions(&[
            YOU.activates(AMINATOU, 2),
            Resolve,
            mode(0),
            YOU.controls(GIANT, 1),
            LEFT.controls(SAMBAR, 1),
            RIGHT.controls(BEARS, 1),
            YOU.controls(AMINATOU, 1),
            YOU.controls(names::PLAINS, 1),
            LEFT.controls(names::ISLAND, 1),
            RIGHT.controls(names::FOREST, 1),
            advance_to(2, TurnStep::PrecombatMain),
            YOU.controls(GIANT, 1),
            LEFT.controls(SAMBAR, 1),
        ]),
    ROUND
        .titled("Aminatou's right gives each player what the player to their right controls")
        .actions(&[
            YOU.activates(AMINATOU, 2),
            Resolve,
            mode(1),
            YOU.controls(SAMBAR, 1),
            LEFT.controls(BEARS, 1),
            RIGHT.controls(GIANT, 1),
            YOU.controls(AMINATOU, 1),
        ]),
    ROUND
        .titled("another player's Aminatou moves while the one whose ability it is stays")
        .permanents(P1, &[loyal(AMINATOU, 3)])
        .actions(&[
            YOU.activates(AMINATOU, 2),
            Resolve,
            mode(1),
            YOU.has_loyalty(AMINATOU, 1),
            LEFT.controls(AMINATOU, 0),
            RIGHT.has_loyalty(AMINATOU, 3),
        ]),
    ROUND
        .titled("an Aminatou that paid all its loyalty leaves no other Aminatou behind")
        .replace_permanents(P0, &[loyal(AMINATOU, 6), Permanent::new(BEARS)])
        .permanents(P1, &[loyal(AMINATOU, 3)])
        .actions(&[
            YOU.activates(AMINATOU, 2),
            Resolve,
            mode(0),
            YOU.has_loyalty(AMINATOU, 3),
            LEFT.controls(AMINATOU, 0),
            YOU.controls(GIANT, 1),
            RIGHT.controls(BEARS, 1),
        ]),
    ROUND
        .titled("the seat of a player who left is skipped as permanents go around")
        .actions(&[
            YOU.activates(AMINATOU, 2),
            concedes(LEFT),
            Resolve,
            mode(0),
            YOU.controls(SAMBAR, 1),
            RIGHT.controls(BEARS, 1),
        ]),
    ROUND
        .titled("a player who leaves takes what they own and gives back what they were given")
        .actions(&[
            YOU.activates(AMINATOU, 2),
            Resolve,
            mode(0),
            concedes(LEFT),
            YOU.controls(GIANT, 0),
            RIGHT.controls(SAMBAR, 1),
            RIGHT.controls(BEARS, 1),
        ]),
];

/// Balor's three modes, each of which must target a different player.
const MODES_APART: &[Scenario] = &[
    TABLE
        .titled("Balor dying makes one opponent sacrifice an artifact and burns the other")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[BALOR, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[THOPTER, THOPTER])
        .battlefield(P2, &[THOPTER])
        .hand(P2, &[names::FOREST; 4])
        .actions(&[
            YOU.casts(names::MURDER),
            YOU.targets(BALOR),
            Resolve,
            mode(1),
            mode(2),
            YOU.targets_player(LEFT),
            Resolve,
            LEFT.controls(THOPTER, 1),
            RIGHT.controls(THOPTER, 1),
            LEFT.life(20),
            RIGHT.life(16),
        ]),
    TABLE
        .titled("Balor makes an opponent draw three cards and discard three at random")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[BALOR, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::MURDER])
        .actions(&[
            YOU.casts(names::MURDER),
            Resolve,
            mode(0),
            YOU.answers(DecisionKind::Mode, Pick::Pass),
            YOU.deciding(DecisionKind::Target, 2),
            YOU.targets_player(RIGHT),
            Resolve,
            RIGHT.has_cards(Zone::Hand, 0),
            RIGHT.has_cards(Zone::Graveyard, 3),
            LEFT.has_cards(Zone::Graveyard, 0),
        ]),
];

/// The second target is a creature of the opponent to the caster's left, who may copy the spell and
/// is then the caster whose left is asked about.
const BRAWLS: &[Scenario] = &[
    TABLE
        .titled("Barroom Brawl goes around the table, each copy aimed further to the left")
        .hand(P0, &[BRAWL])
        .battlefield(P0, &[GIANT, names::FOREST, names::FOREST])
        .battlefield(P1, &[BEARS, names::SERRA_ANGEL])
        .battlefield(P2, &[SAMBAR, THOPTER])
        .actions(&[
            YOU.casts(BRAWL),
            YOU.deciding(DecisionKind::Target, 2),
            YOU.targets(BEARS),
            Resolve,
            LEFT.yes(),
            LEFT.targets(names::SERRA_ANGEL),
            LEFT.targets(SAMBAR),
            Resolve,
            RIGHT.no(),
            RIGHT.controls(SAMBAR, 0),
            LEFT.controls(names::SERRA_ANGEL, 1),
            LEFT.controls(BEARS, 0),
            YOU.controls(GIANT, 1),
        ]),
    TABLE
        .titled("the opponent to the left may decline to copy Barroom Brawl")
        .hand(P0, &[BRAWL])
        .battlefield(P0, &[GIANT, names::FOREST, names::FOREST])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[SAMBAR])
        .actions(&[
            YOU.casts(BRAWL),
            Resolve,
            LEFT.no(),
            LEFT.controls(BEARS, 0),
            YOU.controls(GIANT, 1),
            RIGHT.controls(SAMBAR, 1),
        ]),
];

/// Order of Succession in hand with the lands to cast it, and one creature for each player.
const SUCCESSION: Scenario = TABLE
    .hand(P0, &[ORDER])
    .battlefield(
        P0,
        &[
            BEARS,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .battlefield(P1, &[GIANT])
    .battlefield(P2, &[SAMBAR]);

/// Everyone takes a creature from the neighbor on the chosen side, all at once, for good.
const CLAIMED: &[Scenario] = &[
    // These two end on an open question, which is what the client draws.
    SUCCESSION
        .titled("Order of Succession asks its caster left or right")
        .actions(&[
            YOU.casts(ORDER),
            Resolve,
            YOU.deciding(DecisionKind::Mode, 2),
        ]),
    SUCCESSION
        .titled("Order of Succession asks each of four players for a creature of their neighbor")
        .seats(4)
        .library(P3, &[names::PLAINS; 9])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[SAMBAR])
        .battlefield(P3, &[GIANT, BEARS])
        .actions(&[
            YOU.casts(ORDER),
            Resolve,
            mode(1),
            YOU.deciding(DecisionKind::ChooseObject, 2),
        ]),
    SUCCESSION
        .titled("Order of Succession to the left gives each player the creature on their left")
        .actions(&[
            YOU.casts(ORDER),
            Resolve,
            mode(0),
            YOU.controls(GIANT, 1),
            LEFT.controls(SAMBAR, 1),
            RIGHT.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            YOU.controls(GIANT, 1),
        ]),
    SUCCESSION
        .titled("Order of Succession to the right gives each player the creature on their right")
        .actions(&[
            YOU.casts(ORDER),
            Resolve,
            mode(1),
            YOU.controls(SAMBAR, 1),
            LEFT.controls(BEARS, 1),
            RIGHT.controls(GIANT, 1),
        ]),
    SUCCESSION
        .titled("a player whose neighbor has no creature gains none and still loses one")
        .replace_permanents(P1, &[])
        .actions(&[
            YOU.casts(ORDER),
            Resolve,
            mode(0),
            LEFT.controls(SAMBAR, 1),
            RIGHT.controls(BEARS, 1),
            YOU.controls(BEARS, 0),
            YOU.controls(SAMBAR, 0),
        ]),
    SUCCESSION
        .titled("with one opponent left no direction is asked and the creatures are exchanged")
        .actions(&[
            YOU.casts(ORDER),
            concedes(RIGHT),
            Resolve,
            YOU.controls(GIANT, 1),
            LEFT.controls(BEARS, 1),
        ]),
];

/// Each player chooses an artifact, a creature and a land of the player to their left, and all of
/// them are destroyed together.
const REBUTTED: &[Scenario] = &[
    // This one ends on an open question, which is what the client draws.
    TABLE
        .titled("Grenzo's Rebuttal asks its caster for the artifact of the player to their left")
        .hand(P0, &[GRENZO])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .battlefield(
            P1,
            &[
                THOPTER,
                SOL_RING,
                SAMBAR,
                BEARS,
                names::ISLAND,
                names::FOREST,
            ],
        )
        .battlefield(P2, &[SAMBAR, BEARS, names::FOREST])
        .actions(&[
            YOU.casts(GRENZO),
            Resolve,
            YOU.deciding(DecisionKind::ChooseObject, 2),
        ]),
    TABLE
        .titled("one artifact creature fills two choices, and the Ogre can be chosen")
        .hand(P0, &[GRENZO])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .battlefield(P1, &[THOPTER, names::ISLAND])
        .battlefield(P2, &[SAMBAR, BEARS, names::FOREST])
        .actions(&[
            YOU.casts(GRENZO),
            Resolve,
            LEFT.picks(SAMBAR),
            YOU.has(Zone::Battlefield, names::MOUNTAIN, 5),
            LEFT.has(Zone::Graveyard, THOPTER, 1),
            LEFT.has(Zone::Graveyard, names::ISLAND, 1),
            RIGHT.has(Zone::Graveyard, SAMBAR, 1),
            RIGHT.has(Zone::Graveyard, names::FOREST, 1),
            RIGHT.controls(BEARS, 1),
            YOU.controls("Ogre Token", 0),
        ]),
    TABLE
        .titled("an identical twin of a chosen permanent is offered for the next type")
        .hand(P0, &[GRENZO])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .battlefield(P1, &[THOPTER, THOPTER])
        .actions(&[
            YOU.casts(GRENZO),
            Resolve,
            YOU.deciding(DecisionKind::ChooseObject, 2),
            YOU.picks(THOPTER),
        ]),
];

/// The three players chosen are different, and each does something else.
const BESTOWED: &[Scenario] = &[
    TABLE
        .titled("Gluntch gives counters, a card and Treasures to three different players")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[GLUNTCH])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            YOU.chooses_player(LEFT),
            LEFT.picks(BEARS),
            YOU.chooses_player(RIGHT),
            LEFT.pt(BEARS, 4, 4),
            LEFT.pt(GIANT, 3, 3),
            RIGHT.has_cards(Zone::Hand, 1),
            YOU.controls(TREASURE, 2),
        ]),
    TABLE
        .titled("the player Gluntch chose puts the counters, so Vorinclex halves an opponent's")
        .interaction(&[names::VORINCLEX_MONSTROUS_RAIDER])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[GLUNTCH, names::VORINCLEX_MONSTROUS_RAIDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            YOU.chooses_player(LEFT),
            YOU.chooses_player(RIGHT),
            LEFT.pt(BEARS, 3, 3),
        ]),
    Scenario::setup()
        .titled("in a two-player game Gluntch has no third player to give Treasures")
        .library(P0, &[names::PLAINS; 9])
        .library(P1, &[names::ISLAND; 9])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[GLUNTCH])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            YOU.chooses_player(LEFT),
            YOU.has_cards(Zone::Hand, 1),
            YOU.controls(TREASURE, 0),
            LEFT.controls(TREASURE, 0),
        ]),
];

/// Lands, then hands, then creatures: the second player is asked which card to discard before
/// which creature to keep.
const BALANCED: &[Scenario] = &[
    TABLE
        .titled("Magus of the Balance leaves each player as many lands, cards and creatures")
        .battlefield(
            P0,
            &[
                MAGUS,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS, BEARS, names::ISLAND, names::ISLAND])
        .battlefield(P2, &[SAMBAR, names::FOREST, names::FOREST, names::FOREST])
        .hand(P0, &[names::PLAINS])
        .hand(P1, &[names::ISLAND, names::ISLAND])
        .hand(P2, &[names::FOREST])
        .actions(&[
            YOU.activates(MAGUS, 0),
            Resolve,
            YOU.controls(names::PLAINS, 2),
            LEFT.controls(names::ISLAND, 2),
            RIGHT.controls(names::FOREST, 2),
            YOU.has_cards(Zone::Hand, 1),
            LEFT.has_cards(Zone::Hand, 1),
            RIGHT.has_cards(Zone::Hand, 1),
            YOU.controls(THOPTER, 1),
            LEFT.controls(BEARS, 1),
            RIGHT.controls(SAMBAR, 1),
        ]),
    TABLE
        .titled("Magus of the Balance evens out lands, then hands, then creatures")
        .battlefield(
            P0,
            &[
                MAGUS,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS, GIANT, names::ISLAND, names::ISLAND])
        .battlefield(P2, &[SAMBAR, names::FOREST, names::FOREST, names::FOREST])
        .hand(P0, &[names::PLAINS])
        .hand(P1, &[BEARS, GIANT])
        .hand(P2, &[names::FOREST])
        .actions(&[
            YOU.activates(MAGUS, 0),
            Resolve,
            // The card to discard, and then the creature to keep.
            LEFT.picks(BEARS),
            LEFT.picks(GIANT),
            YOU.controls(names::PLAINS, 2),
            LEFT.controls(names::ISLAND, 2),
            RIGHT.controls(names::FOREST, 2),
            LEFT.has(Zone::Hand, GIANT, 1),
            LEFT.has(Zone::Hand, BEARS, 0),
            LEFT.controls(GIANT, 1),
            LEFT.controls(BEARS, 0),
            YOU.controls(THOPTER, 1),
            RIGHT.controls(SAMBAR, 1),
        ]),
];

/// The caster's creature sets the most power an opponent's choice may have.
const NO_STRONGER: &[Scenario] = &[
    TABLE
        .titled("Sculpted Sunburst spares one creature of each player, none stronger than yours")
        .hand(P0, &[SUNBURST])
        .battlefield(
            P0,
            &[
                GIANT,
                BEARS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[SAMBAR, BEARS, GIANT])
        .battlefield(P2, &[GIANT])
        .actions(&[
            YOU.casts(SUNBURST),
            Resolve,
            YOU.picks(BEARS),
            LEFT.deciding(DecisionKind::ChooseObject, 2),
            LEFT.picks(BEARS),
            YOU.controls(BEARS, 1),
            YOU.controls(GIANT, 0),
            LEFT.controls(BEARS, 1),
            LEFT.controls(SAMBAR, 0),
            LEFT.controls(GIANT, 0),
            RIGHT.controls(GIANT, 0),
            RIGHT.has(Zone::Exile, GIANT, 1),
        ]),
    TABLE
        .titled("Sculpted Sunburst exiles nothing where its controller has no creature")
        .hand(P0, &[SUNBURST])
        .battlefield(P0, &[names::PLAINS; 5])
        .battlefield(P1, &[SAMBAR, BEARS])
        .actions(&[
            YOU.casts(SUNBURST),
            Resolve,
            LEFT.controls(SAMBAR, 1),
            LEFT.controls(BEARS, 1),
        ]),
];

/// Each opponent in turn order sees the one card milled for them before they pay.
const MILLED_FOR_EACH: &[Scenario] = &[
    TABLE
        .titled("Sivriss mills a card for each opponent and asks that opponent alone to pay")
        .interaction(&[names::MOX_PEARL])
        .library(P0, &[BEARS, GIANT, names::PLAINS, names::PLAINS])
        .battlefield(P0, &[SIVRISS, BEARS, names::MOX_PEARL])
        .actions(&[
            YOU.activates(SIVRISS, 0),
            YOU.deciding(DecisionKind::ChooseObject, 2),
            YOU.picks(names::MOX_PEARL),
            Resolve,
            LEFT.yes(),
            RIGHT.no(),
            LEFT.life(17),
            RIGHT.life(20),
            YOU.controls(BEARS, 1),
            YOU.has(Zone::Graveyard, BEARS, 1),
            YOU.has(Zone::Hand, GIANT, 1),
        ]),
    TABLE
        .titled("Sivriss can be sacrificed to its own ability while it is an artifact")
        .interaction(&[names::MYCOSYNTH_LATTICE])
        .library(P0, &[BEARS, GIANT, names::PLAINS, names::PLAINS])
        .battlefield(P0, &[SIVRISS, names::MYCOSYNTH_LATTICE])
        .actions(&[
            YOU.activates(SIVRISS, 0),
            YOU.picks(SIVRISS),
            Resolve,
            LEFT.no(),
            RIGHT.no(),
            YOU.controls(SIVRISS, 0),
            YOU.has(Zone::Hand, BEARS, 1),
            YOU.has(Zone::Hand, GIANT, 1),
        ]),
];

const fn another_or(actions: &'static [Action]) -> Scenario {
    TABLE
        .titled("a creature that asks for another creature or a permanent of a kind isn't offered")
        .actions(actions)
}

/// "Another creature or an enchantment" offers the other creature and the enchantment, and never the
/// creature whose cost it is, unless that is an enchantment too.
const WARLEADER_PAYS: &[Scenario] = &[another_or(&[
    YOU.activates(WARLEADER, 0),
    YOU.deciding(DecisionKind::ChooseObject, 2),
    YOU.picks(ANTHEM),
    Resolve,
    YOU.controls(BEARS, 1),
    YOU.pt(WARLEADER, 5, 5),
])
.interaction(&[ANTHEM])
.battlefield(P0, &[WARLEADER, BEARS, ANTHEM, names::MOUNTAIN])];

const PRIEST_PAYS: &[Scenario] = &[another_or(&[
    YOU.activates(PRIEST, 1),
    YOU.deciding(DecisionKind::ChooseObject, 2),
    YOU.picks(ANTHEM),
    Resolve,
    Resolve,
    YOU.controls(BEARS, 1),
    YOU.pt(PRIEST, 4, 2),
])
.interaction(&[ANTHEM])
.battlefield(P0, &[PRIEST, BEARS, ANTHEM, names::SWAMP, names::SWAMP])];

const MERCHANT_PAYS: &[Scenario] = &[another_or(&[
    YOU.activates(MERCHANT, 1),
    YOU.deciding(DecisionKind::ChooseObject, 2),
    YOU.picks(TREASURE),
    Resolve,
    YOU.controls(BEARS, 1),
    YOU.controls(MERCHANT, 1),
    YOU.has_cards(Zone::Hand, 1),
])
.battlefield(P0, &[MERCHANT, BEARS, names::SWAMP, names::SWAMP])
.permanents(P0, &[Permanent::token(TREASURE)])];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AMINATOU, ROTATED),
    (BALOR, MODES_APART),
    (BRAWL, BRAWLS),
    (GRENZO, REBUTTED),
    (ORDER, CLAIMED),
    (GLUNTCH, BESTOWED),
    (MAGUS, BALANCED),
    (SUNBURST, NO_STRONGER),
    (SIVRISS, MILLED_FOR_EACH),
    (WARLEADER, WARLEADER_PAYS),
    (PRIEST, PRIEST_PAYS),
    (MERCHANT, MERCHANT_PAYS),
];
