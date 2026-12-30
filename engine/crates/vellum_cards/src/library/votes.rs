//! Votes ([CR 701.38a]): "To vote, each player, starting with a specified player and proceeding in
//! turn order, chooses one of those choices."
//!
//! [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Assertion, Permanent, Player, Resolve, advance_to};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const JUDGMENT: &str = names::COUNCILS_JUDGMENT;
const SQUIRE: &str = names::CUSTODI_SQUIRE;
const VAULT_11: &str = names::VAULT_11_VOTERS_DILEMMA;
const BEARS: &str = names::GRIZZLY_BEARS;
const HILL_GIANT: &str = names::HILL_GIANT;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const PACIFISM: &str = names::PACIFISM;
const TEMPEST: &str = names::FATEFUL_TEMPEST;
const VERDICT: &str = names::MOB_VERDICT;
const DILEMMA: &str = names::PRISONERS_DILEMMA;
const SAFE: &str = names::EXPERT_LEVEL_SAFE;
const DISENCHANT: &str = names::DISENCHANT;
const NEGAN: &str = names::NEGAN_THE_COLD_BLOODED;
const PAST: u8 = 0;
const PRESENT: u8 = 1;
const SILENCE: u8 = 0;
const SNITCH: u8 = 1;
const VALEYARD: &str = names::THE_VALEYARD;
const REPRESENTATIVE: &str = names::BRAGOS_REPRESENTATIVE;
const TRUTH_SPELL: &str = names::TRUTH_OR_CONSEQUENCES;
const TRUTH: u8 = 0;
const CONSEQUENCES: u8 = 1;
const TRIAL: &str = names::TRIAL_OF_A_TIME_LORD;
const INNOCENT: u8 = 0;
const GUILTY: u8 = 1;

/// Three players vote, the caster first and the others in turn order, on the turn of a player
/// who did not start the game. Two past votes mill two cards, whose mana values add up to 3, and
/// each opponent is dealt that much. The present vote exiles the card under them.
const THREE_VOTERS: &[Scenario] =
    &[
        Scenario::new("three players vote in turn order from the caster of Fateful Tempest")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[names::MOUNTAIN; 3])
            .hand(P1, &[TEMPEST])
            .library(
                P1,
                &[
                    names::GRIZZLY_BEARS,
                    names::LIGHTNING_BOLT,
                    names::FOREST,
                    names::ISLAND,
                ],
            )
            .interaction(&[names::LIGHTNING_BOLT])
            .actions(&[
                Player(P1).casts(TEMPEST),
                Resolve,
                Player(P1).chooses_number(PAST),
                Player(P2).chooses_number(PRESENT),
                Player(P0).chooses_number(PAST),
                Player(P1).has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
                Player(P1).has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
                Player(P1).has(Zone::Exile, names::FOREST, 1),
                Player(P0).life(17),
                Player(P1).life(20),
                Player(P2).life(17),
            ]),
    ];

/// "Each player votes for a nonland permanent you don't control. Exile each permanent with the most
/// votes or tied for most votes."
const FOR_PERMANENTS: &[Scenario] = &[
    Scenario::new("Council's Judgment exiles each of two permanents tied for most votes")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[JUDGMENT])
        .battlefield(P1, &[BEARS, HILL_GIANT, ORNITHOPTER])
        .actions(&[
            Player(P0).casts(JUDGMENT),
            Resolve,
            Player(P0).picks(BEARS),
            Player(P1).picks(ORNITHOPTER),
            Player(P1).has(Zone::Exile, BEARS, 1),
            Player(P1).has(Zone::Exile, ORNITHOPTER, 1),
            Player(P1).controls(HILL_GIANT, 1),
        ]),
    Scenario::new("Council's Judgment exiles the one permanent that two of three players name")
        .seats(3)
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[JUDGMENT])
        .battlefield(P1, &[BEARS, HILL_GIANT])
        .battlefield(P2, &[ORNITHOPTER])
        .actions(&[
            Player(P0).casts(JUDGMENT),
            Resolve,
            Player(P0).picks(HILL_GIANT),
            Player(P1).picks(ORNITHOPTER),
            Player(P2).picks(HILL_GIANT),
            Player(P1).has(Zone::Exile, HILL_GIANT, 1),
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(ORNITHOPTER, 1),
        ]),
];

/// "Each player secretly votes for up to one creature, then those votes are revealed. If no
/// creature got votes, each player draws a card. Otherwise, destroy each creature with the most
/// votes or tied for most votes."
const SECRET_CREATURE: &[Scenario] = &[
    Scenario::new("Vault 11 destroys only the creature with two secret votes of three players")
        .seats(3)
        .permanents(
            P0,
            &[Permanent::new(VAULT_11).counters(CounterKind::Lore, 1)],
        )
        .battlefield(P1, &[BEARS, HILL_GIANT])
        .battlefield(P2, &[ORNITHOPTER])
        .library(P0, &[names::PLAINS; 3])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            Player(P0).picks_up_to(HILL_GIANT),
            Player(P1).picks_up_to(ORNITHOPTER),
            Player(P2).picks_up_to(HILL_GIANT),
            Player(P1).has(Zone::Graveyard, HILL_GIANT, 1),
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(ORNITHOPTER, 1),
        ]),
    Scenario::new("Vault 11 has every player draw when all three abstain")
        .seats(3)
        .permanents(
            P0,
            &[Permanent::new(VAULT_11).counters(CounterKind::Lore, 1)],
        )
        .battlefield(P1, &[BEARS])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::SWAMP; 3])
        .library(P2, &[names::FOREST; 3])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            Player(P0).done_picking(),
            Player(P1).done_picking(),
            Player(P2).done_picking(),
            Player(P1).controls(BEARS, 1),
            Player(P0).has_cards(Zone::Hand, 2),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
];

/// Three players, with `P1` casting Mob Verdict and each other player controlling a creature.
const fn verdict(title: &'static str) -> Scenario {
    Scenario::new(title)
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[names::MOUNTAIN; 4])
        .hand(P1, &[VERDICT])
        .library(P1, &[names::PLAINS; 4])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P2, &[BEARS])
}

/// "Each player secretly votes for another player, then those votes are revealed. For each vote an
/// opponent received, Mob Verdict deals 2 damage to that player and each creature that player
/// controls. For each vote you received, draw a card."
const SECRET_PLAYER: &[Scenario] = &[
    verdict("Mob Verdict deals 4 damage to the opponent whom two players voted for").actions(&[
        Player(P1).casts(VERDICT),
        Resolve,
        Player(P1).chooses_player(Player(P0)),
        Player(P2).chooses_player(Player(P0)),
        Player(P0).chooses_player(Player(P1)),
        Player(P0).life(16),
        Player(P0).has(Zone::Graveyard, HILL_GIANT, 1),
        Player(P2).life(20),
        Player(P2).controls(BEARS, 1),
        Player(P1).life(20),
        Player(P1).has_cards(Zone::Hand, 1),
    ]),
    verdict("Mob Verdict deals 2 damage to each opponent with one vote").actions(&[
        Player(P1).casts(VERDICT),
        Resolve,
        Player(P1).chooses_player(Player(P2)),
        Player(P2).chooses_player(Player(P0)),
        Player(P0).chooses_player(Player(P1)),
        Player(P0).life(18),
        Player(P0).controls(HILL_GIANT, 1),
        Player(P2).life(18),
        Player(P2).has(Zone::Graveyard, BEARS, 1),
        Player(P1).has_cards(Zone::Hand, 1),
    ]),
    verdict("Mob Verdict's caster draws two cards for two votes").actions(&[
        Player(P1).casts(VERDICT),
        Resolve,
        Player(P1).chooses_player(Player(P2)),
        Player(P2).chooses_player(Player(P1)),
        Player(P0).chooses_player(Player(P1)),
        Player(P0).life(20),
        Player(P0).controls(HILL_GIANT, 1),
        Player(P2).life(18),
        Player(P2).has(Zone::Graveyard, BEARS, 1),
        Player(P1).life(20),
        Player(P1).has_cards(Zone::Hand, 2),
    ]),
];

/// Three players, with `P0` casting Prisoner's Dilemma.
const fn dilemma(title: &'static str) -> Scenario {
    Scenario::new(title)
        .seats(3)
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[DILEMMA])
}

/// "Each opponent secretly chooses silence or snitch, then the choices are revealed. If each
/// opponent chose silence, Prisoner's Dilemma deals 4 damage to each of them. If each opponent chose
/// snitch, Prisoner's Dilemma deals 8 damage to each of them. Otherwise, Prisoner's Dilemma deals 12
/// damage to each opponent who chose silence."
const SECRET_WORDS: &[Scenario] = &[
    dilemma("Prisoner's Dilemma deals 4 damage to each of two silent opponents").actions(&[
        Player(P0).casts(DILEMMA),
        Resolve,
        Player(P1).chooses_number(SILENCE),
        Player(P2).chooses_number(SILENCE),
        Player(P0).life(20),
        Player(P1).life(16),
        Player(P2).life(16),
    ]),
    dilemma("Prisoner's Dilemma deals 8 damage to each of two snitches").actions(&[
        Player(P0).casts(DILEMMA),
        Resolve,
        Player(P1).chooses_number(SNITCH),
        Player(P2).chooses_number(SNITCH),
        Player(P0).life(20),
        Player(P1).life(12),
        Player(P2).life(12),
    ]),
    dilemma("Prisoner's Dilemma deals 12 damage to the one silent opponent").actions(&[
        Player(P0).casts(DILEMMA),
        Resolve,
        Player(P1).chooses_number(SNITCH),
        Player(P2).chooses_number(SILENCE),
        Player(P0).life(20),
        Player(P1).life(20),
        Player(P2).life(8),
    ]),
    Scenario::new("Prisoner's Dilemma cast with flashback asks the opponents and is exiled")
        .seats(3)
        .battlefield(P0, &[names::MOUNTAIN; 7])
        .graveyard(P0, &[DILEMMA])
        .actions(&[
            Action::Cast {
                player: P0,
                card: DILEMMA,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            Player(P1).chooses_number(SILENCE),
            Player(P2).chooses_number(SNITCH),
            Player(P1).life(8),
            Player(P2).life(20),
            Player(P0).has(Zone::Exile, DILEMMA, 1),
        ]),
];

/// "While voting, you may vote an additional time." A sorcery starts the vote, and its caster has
/// The Valeyard ([CR 701.38d]): "If an effect gives a player multiple votes, those votes all happen
/// at the same time the player would otherwise have voted."
///
/// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
const VOTES_AGAIN: &[Scenario] = &[
    Scenario::new("The Valeyard's controller votes for both options before the opponent votes")
        .interaction(&[TEMPEST, names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, VALEYARD],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, &[BEARS, names::LIGHTNING_BOLT, names::FOREST])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P0).chooses_number(PRESENT),
            Player(P1).chooses_number(PAST),
            Player(P0).has(Zone::Graveyard, BEARS, 1),
            Player(P0).has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
            Player(P0).has(Zone::Exile, names::FOREST, 1),
            Player(P1).life(17),
        ]),
    Scenario::new("The Valeyard's controller declines the additional vote")
        .interaction(&[TEMPEST, names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, VALEYARD],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, &[BEARS, names::LIGHTNING_BOLT, names::FOREST])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Player(P0).answers(DecisionKind::Mode, Pick::Done),
            Player(P1).chooses_number(PRESENT),
            Player(P0).has(Zone::Graveyard, BEARS, 1),
            Player(P0).has(Zone::Exile, names::LIGHTNING_BOLT, 1),
            Player(P0).has(Zone::Library, names::FOREST, 1),
            Player(P1).life(18),
        ]),
    Scenario::new("an opponent with The Valeyard votes twice after the caster")
        .interaction(&[TRUTH_SPELL])
        .battlefield(P0, TRUTH_LANDS)
        .hand(P0, &[TRUTH_SPELL])
        .library(P0, &[names::FOREST; 3])
        .battlefield(P1, &[VALEYARD])
        .actions(&[
            Player(P0).casts(TRUTH_SPELL),
            Resolve,
            Player(P0).chooses_number(CONSEQUENCES),
            Player(P1).chooses_number(TRUTH),
            Player(P1).chooses_number(CONSEQUENCES),
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P0).life(20),
            Player(P1).life(14),
        ]),
    Scenario::new("Brago's Representative's extra vote comes before The Valeyard's optional one")
        .interaction(&[TEMPEST, names::LIGHTNING_BOLT, REPRESENTATIVE])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                VALEYARD,
                REPRESENTATIVE,
            ],
        )
        .hand(P0, &[TEMPEST])
        .library(P0, &[BEARS, names::LIGHTNING_BOLT, names::FOREST])
        .actions(&[
            Player(P0).casts(TEMPEST),
            Resolve,
            Player(P0).chooses_number(PAST),
            Action::assert(Assertion::Decision {
                player: P0,
                kind: DecisionKind::Mode,
                candidates: 2,
            }),
            Player(P0).chooses_number(PAST),
            Action::assert(Assertion::Decision {
                player: P0,
                kind: DecisionKind::Mode,
                candidates: 3,
            }),
            Player(P0).answers(DecisionKind::Mode, Pick::Done),
            Player(P1).chooses_number(PRESENT),
            Player(P0).has(Zone::Graveyard, BEARS, 1),
            Player(P0).has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
            Player(P0).has(Zone::Exile, names::FOREST, 1),
            Player(P1).life(17),
        ]),
];

const TRUTH_LANDS: &[&str] = &[
    names::ISLAND,
    names::ISLAND,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

/// "Each player secretly votes for truth or consequences, then those votes are revealed."
const TRUTH_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Truth or Consequences draws a card for one vote and deals 3 damage for the other",
    )
    .battlefield(P0, TRUTH_LANDS)
    .hand(P0, &[TRUTH_SPELL])
    .library(P0, &[names::FOREST; 3])
    .actions(&[
        Player(P0).casts(TRUTH_SPELL),
        Resolve,
        Player(P0).chooses_number(TRUTH),
        Player(P1).chooses_number(CONSEQUENCES),
        Player(P0).has_cards(Zone::Hand, 1),
        Player(P0).life(20),
        Player(P1).life(17),
    ]),
    Scenario::new("Truth or Consequences deals 6 damage and draws nothing for no truth vote")
        .battlefield(P0, TRUTH_LANDS)
        .hand(P0, &[TRUTH_SPELL])
        .library(P0, &[names::FOREST; 3])
        .actions(&[
            Player(P0).casts(TRUTH_SPELL),
            Resolve,
            Player(P0).chooses_number(CONSEQUENCES),
            Player(P1).chooses_number(CONSEQUENCES),
            Player(P0).has_cards(Zone::Hand, 0),
            Player(P1).life(14),
        ]),
    Scenario::new("the caster of Truth or Consequences draws for the truth votes of three players")
        .seats(3)
        .battlefield(P0, TRUTH_LANDS)
        .hand(P0, &[TRUTH_SPELL])
        .library(P0, &[names::FOREST; 4])
        .actions(&[
            Player(P0).casts(TRUTH_SPELL),
            Resolve,
            Player(P0).chooses_number(TRUTH),
            Player(P1).chooses_number(TRUTH),
            Player(P2).chooses_number(TRUTH),
            Player(P0).has_cards(Zone::Hand, 3),
            Player(P1).life(20),
            Player(P2).life(20),
        ]),
];

const TRIAL_LIBRARY: &[&str] = &[names::PLAINS; 4];

/// "If guilty gets more votes, the owner of each card exiled with this Saga puts that card on the
/// bottom of their library." Otherwise the cards return as the Saga is sacrificed.
const TRIAL_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "two guilty votes put the card exiled with Trial of a Time Lord into its library",
    )
    .permanents(P0, &[Permanent::new(TRIAL).counters(CounterKind::Lore, 2)])
    .library(P0, TRIAL_LIBRARY)
    .library(P1, TRIAL_LIBRARY)
    .battlefield(P1, &[BEARS])
    .at(1, P0, TurnStep::Upkeep)
    .actions(&[
        advance_to(1, TurnStep::PrecombatMain),
        Resolve,
        Player(P1).has(Zone::Exile, BEARS, 1),
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        Player(P0).chooses_number(GUILTY),
        Player(P1).chooses_number(GUILTY),
        Player(P1).has(Zone::Library, BEARS, 1),
        Player(P0).has(Zone::Graveyard, TRIAL, 1),
    ]),
    Scenario::new("a tied vote returns the card as Trial of a Time Lord is sacrificed")
        .permanents(P0, &[Permanent::new(TRIAL).counters(CounterKind::Lore, 2)])
        .library(P0, TRIAL_LIBRARY)
        .library(P1, TRIAL_LIBRARY)
        .battlefield(P1, &[BEARS])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            Player(P0).chooses_number(GUILTY),
            Player(P1).chooses_number(INNOCENT),
            Player(P1).controls(BEARS, 1),
            Player(P0).has(Zone::Graveyard, TRIAL, 1),
        ]),
    Scenario::new("an additional guilty vote outvotes the opponent's innocent one")
        .interaction(&[VALEYARD])
        .permanents(P0, &[Permanent::new(TRIAL).counters(CounterKind::Lore, 2)])
        .battlefield(P0, &[VALEYARD])
        .library(P0, TRIAL_LIBRARY)
        .library(P1, TRIAL_LIBRARY)
        .battlefield(P1, &[BEARS])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            Player(P0).chooses_number(GUILTY),
            Player(P0).chooses_number(GUILTY),
            Player(P1).chooses_number(INNOCENT),
            Player(P1).has(Zone::Library, BEARS, 1),
            Player(P1).controls(BEARS, 0),
        ]),
];

/// Three cards that the abilities of Expert-Level Safe may exile, and one that stays.
const HOARD: &[&str] = &[names::FOREST, names::ISLAND, names::SWAMP, names::PLAINS];

/// A game in which P0 casts Expert-Level Safe and exiles the top two cards of `HOARD` with it.
const fn safe(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[SAFE])
        .library(P0, HOARD)
}

/// "You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed. If
/// they match, sacrifice this artifact and put all cards exiled with it into their owners' hands.
/// Otherwise, exile the top card of your library face down."
const SECRET_NUMBERS: &[Scenario] = &[
    safe("Expert-Level Safe opens when both players choose the same number").actions(&[
        Player(P0).casts(SAFE),
        Resolve,
        Resolve,
        Player(P0).has_cards(Zone::Exile, 2),
        Player(P0).activates(SAFE, 1),
        Resolve,
        Player(P0).deciding(DecisionKind::Mode, 3),
        Player(P0).chooses_number(3),
        Player(P1).deciding(DecisionKind::Mode, 3),
        Player(P1).chooses_number(3),
        Player(P0).has(Zone::Graveyard, SAFE, 1),
        Player(P0).has(Zone::Hand, names::FOREST, 1),
        Player(P0).has(Zone::Hand, names::ISLAND, 1),
        Player(P0).has_cards(Zone::Exile, 0),
        Player(P0).has_cards(Zone::Library, 2),
    ]),
    safe("Expert-Level Safe takes another card when the numbers differ").actions(&[
        Player(P0).casts(SAFE),
        Resolve,
        Resolve,
        Player(P0).activates(SAFE, 1),
        Resolve,
        Player(P0).chooses_number(1),
        Player(P1).chooses_number(2),
        Player(P0).controls(SAFE, 1),
        Player(P0).tapped(SAFE, 1),
        Player(P0).has_cards(Zone::Exile, 3),
        Player(P0).has(Zone::Exile, names::SWAMP, 1),
        Player(P0).has_cards(Zone::Hand, 0),
    ]),
    Scenario::new("Expert-Level Safe returns a card that it took when the numbers differed")
        .battlefield(P0, &[SAFE, names::PLAINS])
        .library(P0, HOARD)
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            Player(P0).activates(SAFE, 1),
            Resolve,
            Player(P0).chooses_number(1),
            Player(P1).chooses_number(3),
            Player(P0).has(Zone::Exile, names::FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P0).activates(SAFE, 1),
            Resolve,
            Player(P0).chooses_number(1),
            Player(P1).chooses_number(1),
            Player(P0).has(Zone::Graveyard, SAFE, 1),
            Player(P0).has(Zone::Hand, names::FOREST, 1),
            Player(P0).has_cards(Zone::Exile, 0),
        ]),
    safe("Expert-Level Safe destroyed in response still returns the cards exiled with it")
        .battlefield(P1, &[names::PLAINS; 2])
        .hand(P1, &[DISENCHANT])
        .interaction(&[DISENCHANT])
        .actions(&[
            Player(P0).casts(SAFE),
            Resolve,
            Resolve,
            Player(P0).activates(SAFE, 1),
            Player(P1).casts(DISENCHANT),
            // The Safe is the only target. Then nobody can act, so both objects resolve.
            Player(P0).chooses_number(2),
            Player(P1).chooses_number(2),
            Player(P1).has(Zone::Graveyard, DISENCHANT, 1),
            Player(P0).has(Zone::Graveyard, SAFE, 1),
            Player(P0).has(Zone::Hand, names::FOREST, 1),
            Player(P0).has(Zone::Hand, names::ISLAND, 1),
            Player(P0).has_cards(Zone::Exile, 0),
        ]),
    safe("Expert-Level Safe asks only the opponent it targets of two")
        .seats(3)
        .actions(&[
            Player(P0).casts(SAFE),
            Resolve,
            Resolve,
            Player(P0).activates(SAFE, 1),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).chooses_number(2),
            Player(P2).chooses_number(2),
            // P1 was not asked, and the numbers of the other two match.
            Player(P0).has(Zone::Graveyard, SAFE, 1),
            Player(P0).has_cards(Zone::Hand, 2),
        ]),
];

/// P0 casts Negan, whose ability is then on the stack.
const fn negan(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[NEGAN])
}

/// "You and target opponent each secretly choose a creature that player controls. Then those
/// choices are revealed, and that player sacrifices those creatures", and "whenever an opponent
/// sacrifices a creature, you create a Treasure token".
const SECRET_SELECTIONS: &[Scenario] = &[
    negan("Negan has an opponent sacrifice both creatures that were chosen")
        .battlefield(P1, &[BEARS, HILL_GIANT, ORNITHOPTER])
        .actions(&[
            Player(P0).casts(NEGAN),
            Resolve,
            Resolve,
            Player(P0).deciding(DecisionKind::ChooseObject, 3),
            Player(P0).picks(HILL_GIANT),
            Player(P1).picks(ORNITHOPTER),
            Player(P1).controls(BEARS, 1),
            Player(P1).has_cards(Zone::Graveyard, 2),
            // The two triggers name different creatures, so P0 orders them.
            Player(P0).chooses(DecisionKind::TriggerOrder, NEGAN),
            Resolve,
            Resolve,
            Player(P0).controls(TREASURE_TOKEN, 2),
        ]),
    negan("Negan has one creature sacrificed once when both players chose it")
        .battlefield(P1, &[BEARS, HILL_GIANT])
        .actions(&[
            Player(P0).casts(NEGAN),
            Resolve,
            Resolve,
            Player(P0).picks(HILL_GIANT),
            Player(P1).picks(HILL_GIANT),
            Player(P1).controls(BEARS, 1),
            Player(P1).has(Zone::Graveyard, HILL_GIANT, 1),
            Resolve,
            Player(P0).controls(TREASURE_TOKEN, 1),
        ]),
    negan("Negan takes an opponent's only creature without asking")
        .battlefield(P1, &[BEARS])
        .actions(&[
            Player(P0).casts(NEGAN),
            Resolve,
            Resolve,
            Player(P1).has(Zone::Graveyard, BEARS, 1),
            Resolve,
            Player(P0).controls(TREASURE_TOKEN, 1),
        ]),
    // P1 is neither asked nor affected.
    negan("Negan leaves the creatures of a third player alone")
        .seats(3)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[HILL_GIANT, ORNITHOPTER])
        .actions(&[
            Player(P0).casts(NEGAN),
            Resolve,
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).picks(HILL_GIANT),
            Player(P2).picks(ORNITHOPTER),
            Player(P1).controls(BEARS, 1),
            Player(P2).has_cards(Zone::Graveyard, 2),
            Player(P0).chooses(DecisionKind::TriggerOrder, NEGAN),
            Resolve,
            Resolve,
            Player(P0).controls(TREASURE_TOKEN, 2),
        ]),
];

/// "When Custodi Squire enters, starting with you, each player votes for an artifact, creature,
/// or enchantment card in your graveyard. Return each card with the most votes or tied for most
/// votes to your hand."
const FOR_GRAVEYARD_CARDS: &[Scenario] = &[
    Scenario::new("Custodi Squire returns each of two tied cards in a duel")
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[SQUIRE])
        .graveyard(P0, &[BEARS, ORNITHOPTER, PACIFISM])
        .interaction(&[PACIFISM])
        .actions(&[
            Player(P0).casts(SQUIRE),
            Resolve,
            Resolve,
            Player(P0).picks(BEARS),
            Player(P1).picks(ORNITHOPTER),
            Player(P0).has(Zone::Hand, BEARS, 1),
            Player(P0).has(Zone::Hand, ORNITHOPTER, 1),
            Player(P0).has(Zone::Graveyard, PACIFISM, 1),
        ]),
    Scenario::new("Custodi Squire returns all three cards in a three-way tie")
        .seats(3)
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[SQUIRE])
        .graveyard(P0, &[BEARS, ORNITHOPTER, PACIFISM])
        .interaction(&[PACIFISM])
        .actions(&[
            Player(P0).casts(SQUIRE),
            Resolve,
            Resolve,
            Player(P0).picks(BEARS),
            Player(P1).picks(ORNITHOPTER),
            Player(P2).picks(PACIFISM),
            Player(P0).has(Zone::Hand, BEARS, 1),
            Player(P0).has(Zone::Hand, ORNITHOPTER, 1),
            Player(P0).has(Zone::Hand, PACIFISM, 1),
        ]),
    Scenario::new("Custodi Squire returns only the card with two of three votes")
        .seats(3)
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[SQUIRE])
        .graveyard(P0, &[BEARS, ORNITHOPTER, PACIFISM])
        .interaction(&[PACIFISM])
        .actions(&[
            Player(P0).casts(SQUIRE),
            Resolve,
            Resolve,
            Player(P0).picks(ORNITHOPTER),
            Player(P1).picks(BEARS),
            Player(P2).picks(ORNITHOPTER),
            Player(P0).has(Zone::Hand, ORNITHOPTER, 1),
            Player(P0).has(Zone::Graveyard, BEARS, 1),
            Player(P0).has(Zone::Graveyard, PACIFISM, 1),
        ]),
    Scenario::new("Custodi Squire asks nobody when your graveyard has no matching cards")
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[SQUIRE])
        .graveyard(P0, &[names::LIGHTNING_BOLT])
        .interaction(&[names::LIGHTNING_BOLT])
        .actions(&[
            Player(P0).casts(SQUIRE),
            Resolve,
            Resolve,
            Player(P0).controls(SQUIRE, 1),
            Player(P0).has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
            Player(P0).has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEMPEST, THREE_VOTERS),
    (JUDGMENT, FOR_PERMANENTS),
    (SQUIRE, FOR_GRAVEYARD_CARDS),
    (VAULT_11, SECRET_CREATURE),
    (VERDICT, SECRET_PLAYER),
    (DILEMMA, SECRET_WORDS),
    (VALEYARD, VOTES_AGAIN),
    (TRUTH_SPELL, TRUTH_SCENARIOS),
    (TRIAL, TRIAL_SCENARIOS),
    (SAFE, SECRET_NUMBERS),
    (NEGAN, SECRET_SELECTIONS),
];
