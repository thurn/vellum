//! Emblems ([CR 114](https://yawgatog.com/resources/magic-rules/#R114)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TEFERI: &str = names::TEFERI_HERO_OF_DOMINARIA;

/// An emblem is its player's, not its source's
/// ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "The emblem is both owned
/// and controlled by that player." The planeswalker that made it is put into its owner's
/// graveyard with no loyalty left, and the emblem's ability triggers on that player's next
/// draw all the same.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("An emblem's ability triggers after the permanent that made it is gone")
            .permanents(
                P0,
                &[Permanent::new(TEFERI).counters(CounterKind::Loyalty, 8)],
            )
            .library(P0, &[names::ISLAND, names::ISLAND])
            .permanents(
                P1,
                &[
                    Permanent::new(props::ARTIFACT.card),
                    Permanent::new(names::ISLAND),
                ],
            )
            .library(P1, &[names::ISLAND])
            .actions(&[
                Action::activate(P0, TEFERI, 2),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(TEFERI),
                    count: 1,
                }),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, props::ARTIFACT.card),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::ARTIFACT.card),
                    count: 1,
                }),
            ]),
    ];

const HUORN: &str = names::ENRAGED_HUORN;
const WURM: &str = names::CRAW_WURM;

/// The Ring tempts a player each time Enraged Huorn enters (CR 701.54a), and its emblem gains
/// its next ability each time (CR 701.54c): two temptations make the Ring-bearer, chosen both
/// times, loot as it attacks.
pub const RING_TEMPTS_TWICE: &[Scenario] =
    &[
        Scenario::new("The Ring tempts twice, and the Ring-bearer loots as it attacks")
            .battlefield(
                P0,
                &[
                    WURM,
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
            .hand(P0, &[HUORN, HUORN])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(HUORN),
                Resolve,
                Resolve,
                Action::choose(P0, DecisionKind::ChooseObject, WURM),
                ME.ring_level(1),
                ME.casts(HUORN),
                Resolve,
                Resolve,
                Action::choose(P0, DecisionKind::ChooseObject, WURM),
                ME.ring_level(2),
                ME.ring_bearer(Some(WURM)),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::pass(P0),
                ME.attacks_with(WURM),
                Resolve,
                ME.has(Zone::Graveyard, names::ISLAND, 1),
            ]),
    ];

/// The Ring's abilities from its second level on (CR 701.54c), with a Hill Giant as the
/// Ring-bearer. Every card that makes the Ring tempt its player creates the emblem, and these
/// exercise its abilities in each such card's check, which plays no other card's scenarios. The
/// emblem is in a game only through such a card, here the Enraged Huorn in
/// the opponent's hand.
pub const RING_LEVELS: &[Scenario] = &[
    // "Whenever your Ring-bearer attacks, draw a card, then discard a card."
    Scenario::new("The Ring's Ring-bearer loots as it attacks")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 2)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            // The card drawn is the only one in hand, so it is the one discarded.
            Resolve,
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Hand, names::ISLAND, 0),
        ]),
    // "Whenever your Ring-bearer becomes blocked by a creature, that creature's controller
    // sacrifices it at end of combat." The 1/4 survives the Hill Giant's 3 damage, so only the
    // Ring puts it into the graveyard.
    Scenario::new("The creature blocking the Ring-bearer is sacrificed at end of combat")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 3)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::HORNED_TURTLE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            Action::choose(P1, DecisionKind::Blocker, names::HORNED_TURTLE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, names::HORNED_TURTLE, 1),
            ME.has(Zone::Graveyard, names::HILL_GIANT, 0),
        ]),
    // "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life."
    Scenario::new("Each opponent loses 3 life as the Ring-bearer connects")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 4)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
];

const CHANDRA: &str = names::CHANDRA_SPARK_HUNTER;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;

/// An emblem is the source of the damage its ability deals, and it has no color
/// ([CR 114.3](https://yawgatog.com/resources/magic-rules/#R1143)): "An emblem has no
/// characteristics other than the abilities defined by the effect that created it. In particular,
/// an emblem has no types, no mana cost, and no color." So protection from red doesn't stop
/// what the emblem of a red planeswalker does.
const EMBLEM_DAMAGE: &[Scenario] = &[
    Scenario::new("An emblem deals damage to a player")
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 7)],
        )
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.activates(CHANDRA, 3),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The emblem of a red planeswalker damages a creature with protection from red")
        .interaction(&[names::ABSOLUTE_LAW])
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 7)],
        )
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[names::ABSOLUTE_LAW, BEARS])
        .actions(&[
            ME.activates(CHANDRA, 3),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "You may sacrifice an artifact or discard a card" as an ability resolves: its controller says
/// which, or neither ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)).
const EITHER_COST: &[Scenario] = &[
    Scenario::new("A resolving ability's either cost is paid with an artifact")
        .battlefield(P0, &[CHANDRA, THOPTER])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(CHANDRA, 1),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.has(Zone::Graveyard, THOPTER, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("A resolving ability's either cost is paid with a card")
        .battlefield(P0, &[CHANDRA, THOPTER])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(CHANDRA, 1),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(THOPTER, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A resolving ability's either cost is declined")
        .battlefield(P0, &[CHANDRA, THOPTER])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(CHANDRA, 1),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Done),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(THOPTER, 1),
            ME.has_loyalty(CHANDRA, 6),
        ]),
];

const KARN: &str = names::KARN_LIVING_LEGACY;
const KARNS_EMBLEM: &str = "Karn, Living Legacy Emblem";

/// Its owner activates an emblem's ability from the command zone ([CR 114.4]): "Abilities of
/// emblems function in the command zone." Nothing in its cost is {T}, so an artifact creature that
/// just arrived can pay it, and it can be activated while there is an artifact to tap.
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
const EMBLEM_ACTIVATED: &[Scenario] = &[
    Scenario::new("Karn's emblem taps an artifact to deal 1 damage")
        .permanents(
            P0,
            &[
                Permanent::new(KARN).counters(CounterKind::Loyalty, 7),
                Permanent::new(THOPTER).sick(),
            ],
        )
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.activates(KARN, 2),
            Resolve,
            ME.has(Zone::Graveyard, KARN, 1),
            ME.activates(KARNS_EMBLEM, 0),
            ME.targets_player(THEM),
            ME.tapped(THOPTER, 1),
            Resolve,
            THEM.life(19),
            // No artifact of theirs is left untapped, and the opponent's pays nothing.
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    Scenario::new("Karn's emblem is activated in the opponent's turn, and only by its owner")
        .permanents(
            P0,
            &[
                Permanent::new(KARN).counters(CounterKind::Loyalty, 7),
                Permanent::new(props::ARTIFACT.card),
            ],
        )
        .battlefield(P1, &[props::ARTIFACT.card])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(KARN, 2),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            // The opponent can only pass.
            THEM.deciding(DecisionKind::Priority, 1),
            THEM.passes(),
            ME.activates(KARNS_EMBLEM, 0),
            ME.targets_player(THEM),
            THEM.life(19),
        ]),
];

const ARLINN: &str = "Arlinn, Embraced by the Moon";
const THIRD: Player = Player(P2);
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const NIGHTHAWK: &str = names::VAMPIRE_NIGHTHAWK;

/// Arlinn with the loyalty for her emblem.
const FULL_MOON: Permanent = Permanent::new(names::ARLINN_KORD)
    .transformed()
    .counters(CounterKind::Loyalty, 6);

/// "Creatures you control have haste and '{T}: This creature deals damage equal to its power to
/// any target.'" is one effect of the emblem with two parts, and a creature has both or neither
/// (see [CR 613.6]). The creature is the source of the damage, and its power is read as the ability
/// resolves ([CR 608.2h]): "If an effect requires information from the game (such as the number of
/// creatures on the battlefield), the answer is determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
const EMBLEM_IN_TWO_PARTS: &[Scenario] = &[
    Scenario::new("A creature that arrives after Arlinn's emblem can tap for damage at once")
        .permanents(
            P0,
            &[FULL_MOON, Permanent::new(FOREST), Permanent::new(FOREST)],
        )
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.has(Zone::Graveyard, names::ARLINN_KORD, 1),
            ME.casts(BEARS),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            ME.tapped(BEARS, 1),
            Resolve,
            THEM.life(18),
            ME.can_activate(BEARS, false),
        ]),
    Scenario::new("A creature pumped in response deals its new power for Arlinn's emblem")
        .interaction(&[names::GIANT_GROWTH])
        .permanents(P0, &[FULL_MOON, Permanent::new(BEARS).sick()])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[names::GIANT_GROWTH])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            // The Bears are the only creature, so the spell targets them unasked.
            THEM.casts(names::GIANT_GROWTH),
            // Nobody can respond to the ability again, so it resolves right after the spell.
            Resolve,
            THEM.life(15),
        ]),
    // The Bears' power is the one they last had on the battlefield (see CR 608.2h): "if it's no
    // longer in that zone, or if the effect has moved it from a public zone to a hidden zone, the
    // effect uses the object's last known information."
    Scenario::new("A creature returned in response still deals damage for Arlinn's emblem")
        .interaction(&[names::UNSUMMON])
        .permanents(P0, &[FULL_MOON, Permanent::new(BEARS).sick()])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[names::UNSUMMON])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            THEM.casts(names::UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            THEM.life(18),
        ]),
    Scenario::new("The creature is the source of the damage, not Arlinn's emblem")
        .permanents(P0, &[FULL_MOON, Permanent::new(NIGHTHAWK).sick()])
        .battlefield(P1, &[WURM])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.activates_granted(NIGHTHAWK, 0),
            ME.targets(WURM),
            Resolve,
            // The Nighthawk's 2 damage has its deathtouch and its lifelink.
            THEM.has(Zone::Graveyard, WURM, 1),
            ME.life(22),
        ]),
    Scenario::new("A creature under two of Arlinn's emblems taps for damage only once")
        .permanents(
            P0,
            &[
                FULL_MOON.counters(CounterKind::Loyalty, 12),
                Permanent::new(BEARS),
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(ARLINN, 2),
            Resolve,
            ME.has(Zone::Graveyard, names::ARLINN_KORD, 1),
            // Activating either instance is the same choice, so one is offered.
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.can_activate(BEARS, false),
        ]),
    Scenario::new("A creature an opponent takes loses what Arlinn's emblem gave it")
        .interaction(&[names::ACT_OF_TREASON])
        .permanents(P0, &[FULL_MOON, Permanent::new(BEARS)])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[names::ACT_OF_TREASON])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::ACT_OF_TREASON),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.can_activate(BEARS, false),
        ]),
    // P0 has the emblem and takes P1's creature, and the ability hits P2, who has a creature of
    // their own that the emblem gives nothing.
    Scenario::new("A creature taken for the turn deals damage to a third player")
        .interaction(&[names::ACT_OF_TREASON])
        .seats(3)
        .permanents(
            P0,
            &[
                FULL_MOON,
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[names::ACT_OF_TREASON])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[NIGHTHAWK])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(ARLINN, 2),
            Resolve,
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(BEARS),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(THIRD),
            Resolve,
            THIRD.life(18),
            THEM.life(20),
            // The creature is its owner's again, and the emblem gives neither opponent anything.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.controls(BEARS, 1),
            THEM.can_activate(BEARS, false),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            THIRD.can_activate(NIGHTHAWK, false),
        ]),
];

const GARRUK: &str = names::GARRUK_APEX_PREDATOR;
const HILL: &str = names::HILL_GIANT;

/// Garruk with the loyalty for his emblem.
const APEX: Permanent = Permanent::new(GARRUK).counters(CounterKind::Loyalty, 8);

/// The emblem is the targeted opponent's ([CR 114.2]): "The emblem is both owned and controlled
/// by that player." "Attacks you" is an attack on that player alone, by anyone's creature, and not
/// an attack on a planeswalker or a battle of theirs
/// ([CR 508.3b](https://yawgatog.com/resources/magic-rules/#R5083b)).
///
/// [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142
const EMBLEM_ON_AN_OPPONENT: &[Scenario] = &[
    Scenario::new("Garruk's emblem pumps each creature that attacks the opponent who has it")
        .seats(3)
        .permanents(P0, &[APEX, Permanent::new(BEARS), Permanent::new(HILL)])
        .battlefield(P2, &[WURM])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(GARRUK, 3),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            ME.attacks_with(HILL),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            Resolve,
            ME.passes(),
            THIRD.answers(DecisionKind::Blocker, Pick::Done),
            ME.pt(BEARS, 7, 7),
            ME.pt(HILL, 3, 3),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
            THIRD.life(17),
            ME.pt(BEARS, 7, 7),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(BEARS, 2, 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            THIRD.passes(),
            THIRD.attacks_with(WURM),
            THIRD.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            THIRD.pt(WURM, 11, 9),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(2),
        ]),
    Scenario::new("Garruk's emblem ignores an attack on its player's planeswalker")
        .permanents(P0, &[APEX, Permanent::new(WURM)])
        .battlefield(P1, &[props::PLANESWALKER.card])
        .actions(&[
            ME.activates(GARRUK, 3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WURM),
            ME.chooses(DecisionKind::AttackTarget, props::PLANESWALKER.card),
            stack(0),
            ME.pt(WURM, 6, 4),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Garruk's emblem ignores an attack on a battle its player protects")
        .interaction(&[names::INVASION_OF_ZENDIKAR])
        .permanents(P0, &[APEX, Permanent::new(BEARS)])
        .battlefield(P0, &[names::INVASION_OF_ZENDIKAR])
        .actions(&[
            ME.activates(GARRUK, 3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, names::INVASION_OF_ZENDIKAR),
            advance_to(1, TurnStep::PostcombatMain),
            // The emblem would have made the Bears 7/7 until the end of the turn.
            ME.pt(BEARS, 2, 2),
            THEM.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TEFERI_HERO_OF_DOMINARIA, SCENARIOS),
    (names::ENRAGED_HUORN, RING_TEMPTS_TWICE),
    (vellum_card::designations::RING_NAME, RING_LEVELS),
    (CHANDRA, EMBLEM_DAMAGE),
    (CHANDRA, EITHER_COST),
    (KARN, EMBLEM_ACTIVATED),
    (names::ARLINN_KORD, EMBLEM_IN_TWO_PARTS),
    (GARRUK, EMBLEM_ON_AN_OPPONENT),
];
