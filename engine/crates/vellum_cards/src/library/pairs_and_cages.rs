//! Five Commander cards, each with a clause about one relation: damage between the two players a
//! permanent chose ([`vellum_card::DamageMatch::BETWEEN_CHOSEN_PLAYERS`]), abilities of the exiled
//! cards with a counter that a player owns ([`vellum_card::LentFrom::Exile`]), an opponent chosen in
//! secret as a permanent enters ([`vellum_card::Replacement::CHOOSE_OPPONENT_SECRETLY`]), a cost
//! that falls by the casts of the commander being cast ([`vellum_card::SpellCost::LessByItsOwn`]) and
//! a target that the attacking player chooses
//! ([`vellum_card::TargetSpec::of_attacking_players_choice`]).

use vellum_card::TurnStep;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{GameFormat, ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::attacks;
use crate::{names, props};

const FEUD: &str = names::BITTER_FEUD;
const MAIRSIL: &str = names::MAIRSIL_THE_PRETENDER;
const EMISSARY: &str = names::EMISSARY_OF_GRUDGES;
const MYTH: &str = names::MYTH_UNBOUND;
const INERTIA: &str = names::CURSE_OF_INERTIA;

const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const GRISELBRAND: &str = names::GRISELBRAND;
const PINGER: &str = names::PRODIGAL_SORCERER;
const TREASON: &str = names::ACT_OF_TREASON;
const UNSUMMON: &str = names::UNSUMMON;
const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const BEACON: &str = names::COMMAND_BEACON;
const TIDE: &str = names::DEVASTATION_TIDE;
/// A 1/1 with hexproof.
const BOGLE: &str = names::SLIPPERY_BOGLE;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ELK: &str = props::VANILLA.card;
const SPIRIT: &str = props::FLIER.card;

const SECOND: Player = Player(P1);
const THIRD: Player = Player(P2);

/// Player 0's first main phase in a game of three, with cards to draw for everyone.
const TABLE: Scenario = Scenario::new("table")
    .seats(3)
    .at(1, P0, TurnStep::PrecombatMain)
    .library(P0, &[PLAINS; 9])
    .library(P1, &[ISLAND; 9])
    .library(P2, &[FOREST; 9]);

/// Player 0 casts Bitter Feud, and each player has more Lightning Bolts than they cast, so that
/// nothing resolves unasked.
const FEUDING: Scenario = TABLE
    .interaction(&[BOLT, URZA])
    .battlefield(P0, &[MOUNTAIN; 7])
    .hand(P0, &[FEUD, BOLT, BOLT])
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, DREADMAW])
    .hand(P1, &[BOLT; 3])
    .battlefield(P2, &[MOUNTAIN, MOUNTAIN, URZA])
    .hand(P2, &[BOLT; 2]);

const FEUDS: &[Scenario] = &[
    FEUDING
        .titled("Bitter Feud doubles damage between the two chosen players in both directions")
        .actions(&[
            ME.casts(FEUD),
            Resolve,
            // "Choose two players" need not include you.
            ME.chooses_player(SECOND),
            ME.chooses_player(THIRD),
            // The player who chose is neither of the two.
            ME.casts(BOLT),
            ME.targets_player(SECOND),
            Resolve,
            SECOND.life(17),
            ME.passes(),
            SECOND.casts(BOLT),
            SECOND.targets_player(THIRD),
            Resolve,
            THIRD.life(14),
            ME.passes(),
            SECOND.passes(),
            THIRD.casts(BOLT),
            THIRD.targets_player(SECOND),
            Resolve,
            SECOND.life(11),
        ]),
    FEUDING
        .titled("Bitter Feud doubles damage to the other player's permanents and not to one's own")
        .actions(&[
            ME.casts(FEUD),
            Resolve,
            ME.chooses_player(SECOND),
            ME.chooses_player(THIRD),
            ME.passes(),
            SECOND.casts(BOLT),
            SECOND.targets(URZA),
            Resolve,
            THIRD.controls(URZA, 0),
            // Three damage doesn't destroy a 6/6 of the spell's own controller.
            ME.passes(),
            SECOND.casts(BOLT),
            SECOND.targets(DREADMAW),
            Resolve,
            SECOND.controls(DREADMAW, 1),
        ]),
    // "Two Bitter Feuds will end up multiplying the damage by four."
    Scenario::new("two Bitter Feuds with the same players deal four times the damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 11])
        .hand(P0, &[FEUD, FEUD, BOLT])
        .actions(&[
            ME.casts(FEUD),
            Resolve,
            ME.casts(FEUD),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
    FEUDING
        .titled("Bitter Feud doubles nothing once a chosen player has left the game")
        .life(P2, 5)
        .actions(&[
            ME.casts(FEUD),
            Resolve,
            ME.chooses_player(ME),
            ME.chooses_player(THIRD),
            ME.casts(BOLT),
            ME.targets_player(THIRD),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(SECOND),
            Resolve,
            SECOND.life(17),
        ]),
];

/// Player 0 casts Mairsil with Griselbrand ("Pay 7 life: Draw seven cards.") in the graveyard.
const CAGED: Scenario = Scenario::new("caged")
    .interaction(&[GRISELBRAND])
    .battlefield(P0, &[ISLAND, SWAMP, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[MAIRSIL])
    .graveyard(P0, &[GRISELBRAND])
    .library(P0, &[PLAINS; 30])
    .library(P1, &[ISLAND; 9]);

const CAGES: &[Scenario] = &[
    CAGED
        .titled("Mairsil uses a caged card's ability once each turn")
        .actions(&[
            ME.casts(MAIRSIL),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, GRISELBRAND, 1),
            ME.activates_lent(MAIRSIL, 0, 0),
            Resolve,
            ME.life(13),
            ME.has_cards(Zone::Hand, 7),
            ME.can_activate(MAIRSIL, false),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.activates_lent(MAIRSIL, 0, 0),
            ME.life(6),
        ]),
    CAGED
        .titled("Mairsil may cage a card from hand instead of one from the graveyard")
        .interaction(&[GRISELBRAND, PINGER])
        .hand(P0, &[MAIRSIL, PINGER])
        .actions(&[
            ME.casts(MAIRSIL),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(PINGER),
            ME.has(Zone::Exile, PINGER, 1),
            ME.has(Zone::Graveyard, GRISELBRAND, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates_lent(MAIRSIL, 0, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
    // "If Mairsil returns to the battlefield, it will see all of those exiled cards with cage
    // counters on them." It is a new object, so the ability can be activated again.
    CAGED
        .titled("a Mairsil that returns uses the card it caged before, in the same turn")
        .interaction(&[GRISELBRAND, UNSUMMON])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[MAIRSIL, UNSUMMON])
        .actions(&[
            ME.casts(MAIRSIL),
            Resolve,
            Resolve,
            ME.yes(),
            ME.activates_lent(MAIRSIL, 0, 0),
            Resolve,
            ME.life(13),
            ME.casts(UNSUMMON),
            ME.casts(MAIRSIL),
            Resolve,
            ME.activates_lent(MAIRSIL, 0, 0),
            Resolve,
            ME.life(6),
        ]),
    // "If another player gains control of Mairsil, it will have the abilities of only cards that
    // player owns in exile with cage counters on them."
    CAGED
        .titled("a Mairsil that an opponent took has none of its owner's caged abilities")
        .interaction(&[GRISELBRAND, TREASON])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[TREASON, TREASON])
        .actions(&[
            ME.casts(MAIRSIL),
            Resolve,
            Resolve,
            ME.yes(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            ME.passes(),
            THEM.controls(MAIRSIL, 1),
            THEM.can_activate(MAIRSIL, false),
        ]),
];

/// Player 0 casts Emissary of Grudges, and the others can cast Lightning Bolt in response to nothing.
const GRUDGE: Scenario = Scenario::new("grudge")
    .interaction(&[BOLT])
    .battlefield(P0, &[MOUNTAIN; 6])
    .hand(P0, &[EMISSARY])
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
    .hand(P1, &[BOLT; 3])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[ISLAND; 4]);

const GRUDGES: &[Scenario] = &[
    GRUDGE
        .titled("Emissary of Grudges turns a spell on its caster, and only once")
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.activates(EMISSARY, 1),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(20),
            ME.can_activate(EMISSARY, false),
        ]),
    GRUDGE
        .titled("Emissary of Grudges can leave the target of the spell as it is")
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.activates(EMISSARY, 1),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            THEM.life(20),
            ME.life(17),
        ]),
    GRUDGE
        .titled("Emissary of Grudges moves an ability that targets a permanent you control")
        .interaction(&[PINGER])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BOGLE,
            ],
        )
        .battlefield(P1, &[PINGER])
        .hand(P1, &[])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            ME.passes(),
            THEM.activates(PINGER, 0),
            THEM.targets(EMISSARY),
            ME.activates(EMISSARY, 1),
            Resolve,
            ME.targets(PINGER),
            Resolve,
            THEM.has(Zone::Graveyard, PINGER, 1),
        ]),
    GRUDGE
        .titled("Emissary of Grudges leaves alone a spell that targets nothing of yours")
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, ELK])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ELK),
            THEM.passes(),
            ME.activates(EMISSARY, 1),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, ELK, 1),
        ]),
    TABLE
        .titled("Emissary of Grudges doesn't touch the spell of an opponent who wasn't chosen")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[EMISSARY])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT; 3])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            ME.chooses_player(THIRD),
            SECOND.casts(BOLT),
            SECOND.targets_player(ME),
            SECOND.passes(),
            ME.activates(EMISSARY, 1),
            Resolve,
            Resolve,
            ME.life(17),
            ME.can_activate(EMISSARY, false),
        ]),
    // "This will usually happen because you gained control of another player's Emissary of Grudges."
    GRUDGE
        .titled("a player who takes Emissary of Grudges can't reveal what its owner chose")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, TREASON])
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[BOLT, TREASON])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            THEM.passes(),
            ME.passes(),
            THEM.controls(EMISSARY, 1),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.can_activate(EMISSARY, false),
        ]),
];

/// Player 0's turn in a Commander game of three.
const POD: Scenario = TABLE
    .format(GameFormat::Commander)
    .interaction(&[RAGAVAN, URZA, REKI])
    .command_zone(P0, &[RAGAVAN])
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI]);

const UNBOUND: &[Scenario] = &[
    // {R}, {4} more for two casts, and {2} less for them.
    POD.titled("Myth Unbound takes one mana off for each cast after the commander tax is added")
        .commander_casts(P0, 2)
        .battlefield(P0, &[MYTH, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(RAGAVAN),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.controls(RAGAVAN, 1),
        ]),
    // "Myth Unbound's cost reduction applies even if you're casting your commander from a zone other
    // than the command zone": {2}{U}{U} and no tax.
    POD.titled("Myth Unbound makes a commander cast from hand cost less")
        .interaction(&[RAGAVAN, URZA, REKI, BEACON])
        .command_zone(P0, &[URZA])
        .command_zone(P1, &[RAGAVAN])
        .commander_casts(P0, 1)
        .battlefield(P0, &[MYTH, BEACON, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(BEACON, 1),
            Resolve,
            ME.no(),
            ME.casts(URZA),
            ME.tapped(ISLAND, 3),
        ]),
    POD.titled("Myth Unbound does nothing for an opponent's commander")
        .interaction(&[RAGAVAN, URZA, REKI, UNSUMMON])
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[URZA])
        .command_zone(P1, &[RAGAVAN])
        .commander_casts(P1, 1)
        .battlefield(P0, &[MYTH, ISLAND])
        .hand(P0, &[UNSUMMON])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            SECOND.casts(RAGAVAN),
            SECOND.tapped(MOUNTAIN, 3),
            Resolve,
            SECOND.passes(),
            ME.casts(UNSUMMON),
            SECOND.yes(),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    POD.titled(
        "Myth Unbound draws as your commander goes from the battlefield to the command zone",
    )
    .interaction(&[RAGAVAN, URZA, REKI, UNSUMMON])
    .battlefield(P0, &[MYTH, MOUNTAIN, ISLAND])
    .hand(P0, &[UNSUMMON])
    .actions(&[
        ME.casts(RAGAVAN),
        Resolve,
        ME.casts(UNSUMMON),
        ME.yes(),
        ME.has(Zone::Command, RAGAVAN, 1),
        Resolve,
        ME.has_cards(Zone::Hand, 1),
    ]),
    POD.titled("Myth Unbound draws as your countered commander leaves the graveyard")
        .interaction(&[RAGAVAN, URZA, REKI])
        .battlefield(P0, &[MYTH, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(RAGAVAN),
            SECOND.casts(COUNTERSPELL),
            ME.yes(),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    // "If Myth Unbound leaves the battlefield at the same time as your commander is put into the
    // command zone, its last ability won't trigger."
    POD.titled("Myth Unbound draws nothing when it leaves with your commander")
        .interaction(&[RAGAVAN, URZA, REKI, TIDE])
        .battlefield(
            P0,
            &[MYTH, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[TIDE])
        .actions(&[
            ME.casts(RAGAVAN),
            Resolve,
            ME.casts(TIDE),
            Resolve,
            ME.yes(),
            ME.has(Zone::Command, RAGAVAN, 1),
            ME.has(Zone::Hand, MYTH, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 1),
        ]),
    POD.titled("two Myths Unbound each take their part off and each draw")
        .interaction(&[RAGAVAN, URZA, REKI, UNSUMMON])
        .commander_casts(P0, 1)
        .battlefield(P0, &[MYTH, MYTH, MOUNTAIN, ISLAND])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(RAGAVAN),
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(ISLAND, 0),
            Resolve,
            ME.casts(UNSUMMON),
            ME.yes(),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// Player 0 casts Curse of Inertia on player 1 after combat, and player 2 attacks with two creatures.
const CURSED: Scenario = TABLE
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BOGLE])
    .hand(P0, &[INERTIA])
    .battlefield(P2, &[ELK, SPIRIT]);

const INERT: &[Scenario] = &[
    // "A creature with hexproof controlled by the player who controls Curse of Inertia could be
    // chosen, even though another player may be choosing the target." It triggers "no matter how
    // many creatures that player attacks with" once.
    CURSED
        .titled("the attacking player taps the hexproof creature of Curse of Inertia's controller")
        .actions(&[
            ME.casts(INERTIA),
            ME.targets_player(SECOND),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(ELK),
            attacks(THIRD, SECOND),
            THIRD.attacks_with(SPIRIT),
            attacks(THIRD, SECOND),
            THIRD.targets(BOGLE),
            Resolve,
            THIRD.yes(),
            ME.tapped(BOGLE, 1),
            stack(0),
        ]),
    CURSED
        .titled("the attacking player may untap the attacker with Curse of Inertia")
        .actions(&[
            ME.casts(INERTIA),
            ME.targets_player(SECOND),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(ELK),
            attacks(THIRD, SECOND),
            THIRD.done_attacking(),
            THIRD.targets(ELK),
            Resolve,
            THIRD.yes(),
            THIRD.tapped(ELK, 0),
        ]),
    CURSED
        .titled("the attacking player may do nothing with Curse of Inertia")
        .actions(&[
            ME.casts(INERTIA),
            ME.targets_player(SECOND),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(ELK),
            attacks(THIRD, SECOND),
            THIRD.done_attacking(),
            THIRD.targets(ELK),
            Resolve,
            THIRD.no(),
            THIRD.tapped(ELK, 1),
        ]),
    CURSED
        .titled("an attack on the enchanted player's planeswalker doesn't trigger Curse of Inertia")
        .permanents(P1, &[Permanent::new(props::PLANESWALKER.card)])
        .actions(&[
            ME.casts(INERTIA),
            ME.targets_player(SECOND),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(ELK),
            THIRD.chooses(
                vellum_engine::DecisionKind::AttackTarget,
                props::PLANESWALKER.card,
            ),
            THIRD.done_attacking(),
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FEUD, FEUDS),
    (MAIRSIL, CAGES),
    (EMISSARY, GRUDGES),
    (MYTH, UNBOUND),
    (INERTIA, INERT),
];
