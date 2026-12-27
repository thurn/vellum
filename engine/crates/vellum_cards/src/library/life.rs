//! Life ([CR 119](https://yawgatog.com/resources/magic-rules/#R119)).

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};

use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

/// A player who can't gain life gains none from lifelink, and the damage is still dealt
/// ([CR 119.7](https://yawgatog.com/resources/magic-rules/#R1197)): "If an effect says that a
/// player can't gain life, that player can't make an exchange such that the player's life
/// total would become higher". Below 7 life, Griselbrand's ability is not offered, so no
/// priority interrupts combat, and the life totals are read at the opponent's next turn.
pub const CANT_GAIN_LIFE: &[Scenario] =
    &[
        Scenario::new("A player who can't gain life gains nothing from lifelink")
            .interaction(&[names::GRISELBRAND])
            .battlefield(P0, &[names::GRISELBRAND])
            .life(P0, 6)
            .permanents(P1, &[Permanent::new(names::RAMPAGING_FEROCIDON).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::GRISELBRAND),
                THEM.life(13),
                ME.life(6),
            ]),
    ];

const PRIDEMATE: &str = names::AJANIS_PRIDEMATE;
const LIFELINKER: &str = names::CHILD_OF_NIGHT;
/// A 2/3 with deathtouch and lifelink, whose 2 damage is lethal damage to two blockers.
const SPLITTER: &str = names::GIFTED_AETHERBORN;

/// "Whenever you gain life" triggers once for each life gain event (see [CR 119.9]), and each
/// source with lifelink is its own event ([CR 702.15e]): "If multiple sources with lifelink
/// deal damage at the same time, they cause separate life gain events". One lifelinker dealing
/// combat damage to two blockers at once is one event, and two lifelinkers are two. With
/// deathtouch, 1 damage is lethal, so Gifted Aetherborn deals 1 to each blocker.
///
/// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
/// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
pub const GAINS_LIFE: &[Scenario] = &[
    Scenario::new("A double-blocked lifelinker gives Ajani's Pridemate one counter")
        .battlefield(P0, &[PRIDEMATE, SPLITTER])
        .battlefield(P1, &[names::GRIZZLY_BEARS, props::VANILLA.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPLITTER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, names::GRIZZLY_BEARS),
            THEM.chooses(DecisionKind::Blocker, props::VANILLA.card),
            ME.chooses(DecisionKind::DamageDivision, names::GRIZZLY_BEARS),
            ME.chooses(DecisionKind::DamageDivision, props::VANILLA.card),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(22),
            THEM.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
            THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
            ME.counters(PRIDEMATE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Two lifelinkers give Ajani's Pridemate two counters")
        .battlefield(P0, &[PRIDEMATE, LIFELINKER, LIFELINKER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIFELINKER),
            ME.attacks_with(LIFELINKER),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(24),
            THEM.life(16),
            ME.counters(PRIDEMATE, CounterKind::PlusOne, 2),
        ]),
];

const BLOOD: &str = names::EXQUISITE_BLOOD;

/// "Whenever an opponent loses life" triggers once for each life loss event. All the combat
/// damage of a step is dealt at once ([CR 510.2]): "all combat damage that's been assigned is
/// dealt simultaneously", so two attackers make the defending player lose life once, and
/// Exquisite Blood's one gain gives Ajani's Pridemate one counter. Paying life is losing it
/// ([CR 119.4]): "If a player pays life, the payment is subtracted from their life total; in
/// other words, the player loses that much life."
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
pub const LOSES_LIFE: &[Scenario] = &[
    Scenario::new("Two attackers' combat damage triggers Exquisite Blood once")
        .interaction(&[PRIDEMATE])
        .battlefield(
            P0,
            &[BLOOD, PRIDEMATE, names::GRIZZLY_BEARS, names::GRIZZLY_BEARS],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::GRIZZLY_BEARS),
            ME.attacks_with(names::GRIZZLY_BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(24),
            ME.counters(PRIDEMATE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("An opponent paying life for Snuff Out triggers Exquisite Blood")
        .interaction(&[names::SNUFF_OUT])
        .battlefield(P0, &[BLOOD])
        .permanents(P0, &[Permanent::new(names::GRIZZLY_BEARS).tapped()])
        .battlefield(P1, &[names::SWAMP])
        .hand(P1, &[names::SNUFF_OUT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            Action::Cast {
                player: P1,
                card: names::SNUFF_OUT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            THEM.life(16),
            Resolve,
            ME.life(24),
            Resolve,
            ME.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("An opponent losing life to their Thoughtseize triggers Exquisite Blood")
        .interaction(&[names::THOUGHTSEIZE])
        .battlefield(P0, &[BLOOD])
        .hand(P0, &[props::ARTIFACT.card])
        .battlefield(P1, &[names::SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            THEM.life(18),
            Resolve,
            ME.life(22),
            ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
        ]),
    // Both players lose life at once: at 0 life, Exquisite Blood's controller loses the game
    // as a state-based action before its trigger can resolve (see CR 704.5a).
    Scenario::new("Exquisite Blood's controller at 0 life loses before its trigger resolves")
        .interaction(&[names::BLOOD_TOLL_HARPY])
        .life(P0, 1)
        .battlefield(P0, &[BLOOD, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::BLOOD_TOLL_HARPY])
        .actions(&[
            ME.casts(names::BLOOD_TOLL_HARPY),
            Resolve,
            Resolve,
            wins(THEM),
        ]),
];

/// A triggered ability that an Aura grants to a creature triggers as a printed one does
/// ([CR 113.2c]): "An object may also be granted additional abilities by a spell or ability."
/// Vampire Nighthawk enchanted by Light of Promise deals 2 combat damage with lifelink, one
/// gain of 2 (the opponent's tapped Grizzly Bears can't block), and the granted "put that many +1/+1 counters on this creature" puts two.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
pub const GRANTED_GAINS_LIFE: &[Scenario] =
    &[
        Scenario::new(
            "Light of Promise gives Vampire Nighthawk two counters for its combat damage",
        )
        .battlefield(
            P0,
            &[
                names::VAMPIRE_NIGHTHAWK,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .permanents(P1, &[Permanent::new(names::GRIZZLY_BEARS).tapped()])
        .hand(P0, &[names::LIGHT_OF_PROMISE])
        .actions(&[
            ME.casts(names::LIGHT_OF_PROMISE),
            ME.targets(names::VAMPIRE_NIGHTHAWK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::VAMPIRE_NIGHTHAWK),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(22),
            ME.counters(names::VAMPIRE_NIGHTHAWK, CounterKind::PlusOne, 2),
        ]),
    ];

const ANGEL: &str = names::PLATINUM_ANGEL;

/// The controller keeps playing through a loss condition. Life and poison still
/// matter on the next check, but an empty draw only matters once (see CR 704.5b).
pub const GAME_LOCKS: &[Scenario] = &[
    Scenario::new("Platinum Angel keeps its controller alive at zero until Shatter destroys it")
        .interaction(&[names::LIGHTNING_BOLT, names::SHATTER])
        .life(P1, 3)
        .battlefield(P1, &[ANGEL])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[names::LIGHTNING_BOLT, names::SHATTER])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(0),
            ME.casts(names::SHATTER),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("Platinum Angel prevents a loss on the second draw from a one-card library")
        .interaction(&[names::CEREBRAL_VORTEX])
        .battlefield(P1, &[ANGEL])
        .library(P1, &[names::PLAINS])
        .battlefield(P0, &[names::ISLAND, names::MOUNTAIN, names::ISLAND])
        .hand(P0, &[names::CEREBRAL_VORTEX])
        .actions(&[
            ME.casts(names::CEREBRAL_VORTEX),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Hand, names::PLAINS, 1),
            THEM.life(19),
        ]),
    Scenario::new("Platinum Angel keeps its controller alive at ten poison counters")
        .battlefield(P0, &[names::GLISTENER_ELF])
        .permanents(P1, &[Permanent::new(ANGEL).tapped()])
        .player_counters(
            P1,
            &[vellum_scenario_types::Counters {
                kind: CounterKind::Poison,
                count: 9,
            }],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::GLISTENER_ELF),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.player_counters(CounterKind::Poison, 10),
        ]),
    Scenario::new("Platinum Angel stops an opponent from winning with Thassa's Oracle")
        .interaction(&[names::THASSAS_ORACLE])
        .battlefield(P1, &[ANGEL])
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[names::THASSAS_ORACLE, names::FOREST])
        .library(P0, &[])
        .actions(&[
            ME.casts(names::THASSAS_ORACLE),
            Resolve,
            Resolve,
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new(
        "Platinum Angel does not prevent its controller from winning with Thassa's Oracle",
    )
    .interaction(&[names::THASSAS_ORACLE])
    .battlefield(P0, &[ANGEL, names::ISLAND, names::ISLAND])
    .hand(P0, &[names::THASSAS_ORACLE])
    .library(P0, &[])
    .actions(&[ME.casts(names::THASSAS_ORACLE), Resolve, Resolve, wins(ME)]),
    Scenario::new("Platinum Angel does not stop an opponent from losing at zero life")
        .interaction(&[names::LIGHTNING_BOLT])
        .life(P1, 3)
        .battlefield(P0, &[ANGEL, names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            wins(ME),
        ]),
];

/// "Your life total becomes half your starting life total, rounded up." ([CR 119.5]): "If an effect
/// sets a player's life total to a specific number, the player gains or loses the necessary
/// amount of life to end up with the new total." Others see that gain, and a player who can't
/// gain life keeps a lower total.
///
/// [CR 119.5]: https://yawgatog.com/resources/magic-rules/#R1195
pub const LIFE_BECOMES: &[Scenario] = &[
    Scenario::new("The Endstone takes a higher life total down to half the starting one")
        .battlefield(P0, &[names::THE_ENDSTONE])
        .life(P0, 17)
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.life(10),
            THEM.life(20),
        ]),
    Scenario::new("The Endstone's rise to half the starting life total is life gained")
        .interaction(&[PRIDEMATE])
        .battlefield(P0, &[names::THE_ENDSTONE])
        .permanents(P0, &[Permanent::new(PRIDEMATE).tapped()])
        .life(P0, 3)
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.life(10),
            Resolve,
            ME.counters(PRIDEMATE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("The Endstone does nothing for a player who can't gain life")
        .interaction(&[names::RAMPAGING_FEROCIDON])
        .battlefield(P0, &[names::THE_ENDSTONE])
        .battlefield(P1, &[names::RAMPAGING_FEROCIDON])
        .life(P0, 3)
        .actions(&[advance_to(1, TurnStep::End), Resolve, ME.life(3)]),
];

const HOPE: &str = names::BLAZING_HOPE;
const COURSER: &str = names::CENTAUR_COURSER;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const RUMBLER: &str = names::CHAR_RUMBLER;

/// Three seats at different life totals: P0 at 3, P1 at 2 and P2 at 40. Of the creatures, only
/// the two with 3 power are targets for P0, whoever controls them, and the 2/2 would be one for
/// its controller.
const HOPEFUL_POD: Scenario = POD
    .interaction(&[COURSER, GIANT, ADELINE, URZA, REKI])
    .life(P0, 3)
    .life(P1, 2)
    .hand(P0, &[HOPE])
    .battlefield(P0, &[GIANT, names::PLAINS])
    .battlefield(P1, &[COURSER, BEARS]);

/// "Target creature with power greater than or equal to your life total" reads the life total of
/// the player who controls the spell, or the copy of it, as the target is chosen and again as the
/// spell resolves ([CR 608.2b]): "If the spell or ability specifies targets, it checks whether
/// the targets are still legal." A life total below zero compares as itself ([CR 107.1b]): "If a
/// calculation or comparison needs to use a negative value, it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
pub const POWER_AT_LEAST_YOUR_LIFE: &[Scenario] = &[
    HOPEFUL_POD
        .titled("Blazing Hope compares power with its caster's life, not the controller's")
        .actions(&[
            Player(P0).casts(HOPE),
            Player(P0).deciding(DecisionKind::Target, 2),
            Player(P0).targets(COURSER),
            Resolve,
            Player(P1).has(Zone::Exile, COURSER, 1),
            Player(P1).controls(BEARS, 1),
        ]),
    HOPEFUL_POD
        .titled("Blazing Hope can exile its caster's own creature")
        .actions(&[
            Player(P0).casts(HOPE),
            Player(P0).targets(GIANT),
            Resolve,
            Player(P0).has(Zone::Exile, GIANT, 1),
            Player(P1).controls(COURSER, 1),
        ]),
    Scenario::new("Blazing Hope does nothing once its caster has gained life in response")
        .interaction(&[COURSER, names::REVITALIZE])
        .life(P0, 3)
        .hand(P0, &[HOPE, names::REVITALIZE])
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[COURSER])
        .actions(&[
            ME.casts(HOPE),
            ME.casts(names::REVITALIZE),
            Resolve,
            ME.life(6),
            Resolve,
            ME.has(Zone::Graveyard, HOPE, 1),
            THEM.controls(COURSER, 1),
        ]),
    Scenario::new("a copy of Blazing Hope reads the life total of the copy's controller")
        .interaction(&[COURSER, names::TWINCAST])
        .life(P0, 3)
        .life(P1, 2)
        .hand(P0, &[HOPE])
        .hand(P1, &[names::TWINCAST])
        .battlefield(P0, &[BEARS, names::PLAINS])
        .battlefield(P1, &[COURSER, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(HOPE),
            THEM.casts(names::TWINCAST),
            Resolve,
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            THEM.has(Zone::Exile, COURSER, 1),
        ]),
    Scenario::new("Blazing Hope compares a negative power with a negative life total")
        .interaction(&[names::PLATINUM_ANGEL, RUMBLER])
        .life(P0, -1)
        .hand(P0, &[HOPE])
        .battlefield(P0, &[names::PLATINUM_ANGEL, names::PLAINS])
        .battlefield(P1, &[RUMBLER])
        .actions(&[
            ME.casts(HOPE),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(RUMBLER),
            Resolve,
            THEM.has(Zone::Exile, RUMBLER, 1),
        ]),
];

const TREE: &str = names::TREE_OF_PERDITION;
const FRAGMENT: &str = names::CRYPTOLITH_FRAGMENT;
const LUPINE: &str = names::LUPINE_PROTOTYPE;
const FEROCIDON: &str = names::RAMPAGING_FEROCIDON;
const UNSUMMON: &str = names::UNSUMMON;
const GROWTH: &str = names::GIANT_GROWTH;

/// "Exchange target opponent's life total with this creature's toughness"
/// ([CR 701.12g](https://yawgatog.com/resources/magic-rules/#R70112g)). Both values are read
/// before either changes, the toughness is set in layer 7b so that counters and pumps apply after
/// it, and "if the entire exchange can't be completed, no part of the exchange occurs"
/// ([CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a)).
pub const LIFE_AND_TOUGHNESS: &[Scenario] = &[
    Scenario::new("Tree of Perdition trades its toughness for the life of one opponent of two")
        .seats(3)
        .battlefield(P0, &[TREE])
        .life(P2, 30)
        .actions(&[
            ME.activates(TREE, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(13),
            Player(P2).life(30),
            ME.life(20),
            ME.pt(TREE, 0, 20),
        ]),
    Scenario::new("Counters and a later pump apply to the toughness an exchange sets")
        .interaction(&[GROWTH])
        .permanents(
            P0,
            &[Permanent::new(TREE).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P0, &[names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.activates(TREE, 0),
            Resolve,
            THEM.life(15),
            ME.pt(TREE, 2, 22),
            ME.casts(GROWTH),
            Resolve,
            ME.pt(TREE, 5, 25),
        ]),
    Scenario::new("No life changes once Tree of Perdition has left the battlefield")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[TREE, names::ISLAND])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.activates(TREE, 0),
            ME.casts(UNSUMMON),
            Resolve,
            Resolve,
            THEM.life(20),
            ME.has(Zone::Hand, TREE, 1),
        ]),
    Scenario::new("No toughness changes while the opponent can't gain the life to reach it")
        .interaction(&[FEROCIDON])
        .battlefield(P0, &[TREE])
        .battlefield(P1, &[FEROCIDON])
        .life(P1, 5)
        .actions(&[
            ME.activates(TREE, 0),
            Resolve,
            THEM.life(5),
            ME.pt(TREE, 0, 13),
        ]),
];

/// Cryptolith Fragment's mana ability makes every player lose life at once, with no response (see
/// [CR 405.6c](https://yawgatog.com/resources/magic-rules/#R4056c)), and it transforms only if
/// each player has 10 or less life as its trigger would go on the stack and as it resolves (see
/// [CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)).
pub const EVERY_LIFE_TOTAL: &[Scenario] = &[
    Scenario::new("Cryptolith Fragment's mana costs each of three players 1 life")
        .seats(3)
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[FRAGMENT, BEARS])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            ME.life(19),
            THEM.life(19),
            Player(P2).life(19),
        ]),
    Scenario::new("Cryptolith Fragment transforms once all three players have 10 or less life")
        .seats(3)
        .at(3, P2, TurnStep::End)
        .battlefield(P0, &[FRAGMENT])
        .life(P0, 10)
        .life(P1, 3)
        .life(P2, 10)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            ME.pt(names::AURORA_OF_EMRAKUL, 1, 4),
        ]),
    Scenario::new("A third player at 11 life keeps Cryptolith Fragment from triggering")
        .seats(3)
        .at(3, P2, TurnStep::End)
        .battlefield(P0, &[FRAGMENT])
        .life(P0, 10)
        .life(P1, 3)
        .life(P2, 11)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            stack(0),
            ME.controls(FRAGMENT, 1),
        ]),
    Scenario::new("Cryptolith Fragment stays if a player is above 10 life as it resolves")
        .interaction(&[names::REVITALIZE])
        .seats(3)
        .at(3, P2, TurnStep::End)
        .battlefield(P0, &[FRAGMENT, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::REVITALIZE])
        .life(P0, 10)
        .life(P1, 3)
        .life(P2, 10)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            ME.casts(names::REVITALIZE),
            Resolve,
            ME.life(13),
            Resolve,
            ME.controls(FRAGMENT, 1),
        ]),
];

/// "This creature can't attack or block unless a player has no cards in hand." The restriction is
/// read as attackers and blockers are chosen ([CR 508.1c], [CR 509.1b]), and any one player's
/// empty hand lifts it.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
pub const AN_EMPTY_HAND: &[Scenario] = &[
    Scenario::new("Lupine Prototype attacks while a third player has no cards in hand")
        .seats(3)
        .battlefield(P0, &[LUPINE])
        .hand(P0, &[props::ARTIFACT.card])
        .hand(P1, &[props::ARTIFACT.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LUPINE),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        ]),
    Scenario::new("Lupine Prototype can't attack while every player holds a card")
        .seats(3)
        .battlefield(P0, &[LUPINE, BEARS])
        .hand(P0, &[props::ARTIFACT.card])
        .hand(P1, &[props::ARTIFACT.card])
        .hand(P2, &[props::ARTIFACT.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
        ]),
    Scenario::new("Lupine Prototype can't block once the empty hand has drawn a card")
        .battlefield(P0, &[LUPINE, BEARS])
        .hand(P0, &[props::ARTIFACT.card])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.deciding(DecisionKind::Blocker, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::PLATINUM_ANGEL, GAME_LOCKS),
    (names::RAMPAGING_FEROCIDON, CANT_GAIN_LIFE),
    (names::AJANIS_PRIDEMATE, GAINS_LIFE),
    (names::LIGHT_OF_PROMISE, GRANTED_GAINS_LIFE),
    (names::EXQUISITE_BLOOD, LOSES_LIFE),
    (names::THE_ENDSTONE, LIFE_BECOMES),
    (HOPE, POWER_AT_LEAST_YOUR_LIFE),
    (TREE, LIFE_AND_TOUGHNESS),
    (FRAGMENT, EVERY_LIFE_TOTAL),
    (LUPINE, AN_EMPTY_HAND),
];
