//! What a creature did as it attacked, and what happened earlier in the turn: "whenever this
//! creature enlists a creature" ([`vellum_card::Act::Enlists`]), "if a non-Skeleton creature died
//! under your control this turn" ([`vellum_card::ZoneMoves::died`]), "if a creature or
//! planeswalker an opponent controlled was dealt excess damage this turn"
//! ([`vellum_card::Condition::DealtExcessDamage`]), "if this ability has been activated four or more
//! times this turn" ([`vellum_card::Condition::ActivatedAtLeastThisTurn`]) and "whenever you attack
//! this turn" of an ability that remembers a target.

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GUARDIAN: &str = names::GUARDIAN_OF_NEW_BENALIA;
const BALOTH: &str = names::LINEBREAKER_BALOTH;
const GEMRAZER: &str = names::GEMRAZER;
const CONSCRIPT: &str = names::CULT_CONSCRIPT;
const RITH: &str = names::RITH_LIBERATED_PRIMEVAL;
const WHELP: &str = names::DRAGON_WHELP;
const JAYA: &str = names::JAYA_FIERY_NEGOTIATOR;

/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/3.
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A 2/1.
const SAMBAR: &str = props::VANILLA.card;
/// A planeswalker.
const WALKER: &str = props::PLANESWALKER.card;
/// "Lightning Bolt deals 3 damage to any target."
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Shock deals 2 damage to any target."
const SHOCK: &str = names::SHOCK;
/// "Gain control of target creature with mana value 3 or less until end of turn. Untap that
/// creature. It gains haste until end of turn."
const CLAIM: &str = names::CLAIM_THE_FIRSTBORN;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// A 1/1 Skeleton: "{B}: Regenerate this creature."
const SKELETONS: &str = names::DRUDGE_SKELETONS;
/// A 1/2 with deathtouch.
const VIPER: &str = names::WASTELAND_VIPER;
/// A 1/4: "This creature can block any number of creatures."
const GUARD: &str = names::PALACE_GUARD;
const DRAGON: &str = "Dragon Token";

const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const TO_END: Action = advance_to(1, TurnStep::End);
/// Rith and Dragon Whelp start tapped, so that nothing asks whether they attack.
const RESTING_RITH: &[Permanent] = &[Permanent::new(RITH).tapped()];
const RESTING_WHELP: &[Permanent] = &[Permanent::new(WHELP).tapped()];
/// The loyalty ability "Choose target creature an opponent controls. Whenever you attack this turn,
/// Jaya deals damage equal to the number of attacking creatures to that creature."
const CHOOSE_TARGET: u8 = 2;

/// "Whenever this creature enlists a creature, scry 2" ([CR 702.154c]): "A creature “enlists”
/// another creature when you pay the cost of the creature’s enlist ability by tapping the other
/// creature."
///
/// [CR 702.154c]: https://yawgatog.com/resources/magic-rules/#R702154c
const ENLISTED: &[Scenario] = &[
    Scenario::new("Guardian of New Benalia scries as it enlists a creature")
        .battlefield(P0, &[GUARDIAN, WATCHWOLF])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(GUARDIAN),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            ME.picks(WATCHWOLF),
            ME.tapped(WATCHWOLF, 1),
            // Its own ability goes on the stack first, so enlist's resolves before it.
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: GUARDIAN,
                    ability: 1,
                },
            ),
            stack(2),
            Resolve,
            ME.pt(GUARDIAN, 5, 2),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.done_picking(),
            ME.library_top(&[FOREST, PLAINS, ISLAND]),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
    Scenario::new("Guardian of New Benalia doesn't scry if it enlists nothing")
        .battlefield(P0, &[GUARDIAN, WATCHWOLF])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(GUARDIAN),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            ME.answers(DecisionKind::ChooseObject, Pick::Done),
            stack(0),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
];

/// A mutated permanent whose enlist ability comes from a card under its top card still enlists
/// and gets +X/+0 until end of turn ([CR 702.140e], [CR 702.154a]).
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
/// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
const ENLIST_MERGED: &[Scenario] =
    &[
        Scenario::new("Gemrazer mutated onto Linebreaker Baloth gets +X/+0 when it enlists")
            .interaction(&[GEMRAZER])
            .battlefield(P0, &[FOREST, FOREST, FOREST, BALOTH, WATCHWOLF])
            .hand(P0, &[GEMRAZER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: GEMRAZER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets(BALOTH),
                Resolve,
                ME.yes(),
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(GEMRAZER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.picks(WATCHWOLF),
                ME.tapped(WATCHWOLF, 1),
                stack(1),
                Resolve,
                ME.pt(GEMRAZER, 7, 4),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(13),
            ]),
    ];

/// "Activate only if a non-Skeleton creature died under your control this turn." Who owned the
/// creature changes nothing.
const DIED_UNDER: &[Scenario] = &[
    Scenario::new("Cult Conscript returns once a creature its owner controlled has died")
        .interaction(&[BOLT])
        .battlefield(P0, &[SAMBAR, MOUNTAIN, SWAMP, SWAMP])
        .graveyard(P0, &[CONSCRIPT])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.can_activate(CONSCRIPT, false),
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            ME.activates(CONSCRIPT, 1),
            Resolve,
            ME.controls(CONSCRIPT, 1),
            ME.tapped(CONSCRIPT, 1),
        ]),
    Scenario::new("Cult Conscript stays while only an opponent's creature has died")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, SWAMP, SWAMP])
        .battlefield(P1, &[SAMBAR])
        .graveyard(P0, &[CONSCRIPT])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            ME.can_activate(CONSCRIPT, false),
        ]),
    Scenario::new("Cult Conscript stays while only a Skeleton has died")
        .interaction(&[BOLT, SKELETONS])
        .battlefield(P0, &[SKELETONS, MOUNTAIN, SWAMP, SWAMP])
        .graveyard(P0, &[CONSCRIPT])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(SKELETONS),
            Resolve,
            ME.has(Zone::Graveyard, SKELETONS, 1),
            ME.can_activate(CONSCRIPT, false),
        ]),
    Scenario::new("Cult Conscript returns once a creature its owner had stolen has died")
        .interaction(&[BOLT, CLAIM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP])
        .battlefield(P1, &[SAMBAR])
        .graveyard(P0, &[CONSCRIPT])
        .hand(P0, &[BOLT, CLAIM])
        .actions(&[
            ME.casts(CLAIM),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            ME.activates(CONSCRIPT, 1),
            Resolve,
            ME.controls(CONSCRIPT, 1),
        ]),
];

/// "If a creature or planeswalker an opponent controlled was dealt excess damage this turn"
/// ([CR 120.10]): "If those sources together dealt an amount of damage to a creature greater than
/// lethal damage, excess damage equal to the difference was dealt to that creature."
///
/// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
const EXCESS: &[Scenario] = &[
    Scenario::new("Rith makes a Dragon after a spell deals an opponent's creature excess damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, RESTING_RITH)
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            TO_END,
            stack(1),
            Resolve,
            ME.token_pt(DRAGON, 4, 4),
        ]),
    Scenario::new("Rith makes nothing after an opponent's creature is dealt just lethal damage")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, RESTING_RITH)
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            TO_END,
            stack(0),
        ]),
    Scenario::new("Rith makes nothing after its controller's own creature is dealt excess damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, BEARS])
        .permanents(P0, RESTING_RITH)
        .hand(P0, &[BOLT])
        .actions(&[ME.casts(BOLT), ME.targets(BEARS), Resolve, TO_END, stack(0)]),
    Scenario::new("Rith counts the damage already marked on a creature")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .permanents(P0, RESTING_RITH)
        .battlefield(P1, &[WATCHWOLF])
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WATCHWOLF),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(WATCHWOLF),
            Resolve,
            TO_END,
            stack(1),
        ]),
    Scenario::new("Rith makes a Dragon after a blocker is dealt excess combat damage")
        .battlefield(P0, &[WATCHWOLF])
        .permanents(P0, RESTING_RITH)
        .battlefield(P1, &[BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            TO_END,
            stack(1),
        ]),
    // Neither attacker alone deals more than lethal damage to the 1/4 that blocks both, but with
    // deathtouch every damage past the first is excess (see CR 120.4a).
    Scenario::new("Rith makes a Dragon after a blocker of two is dealt damage beyond deathtouch's")
        .interaction(&[VIPER, GUARD])
        .battlefield(P0, &[VIPER, SAMBAR])
        .permanents(P0, RESTING_RITH)
        .battlefield(P1, &[GUARD])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VIPER),
            ME.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::Blocker, GUARD),
            THEM.chooses(DecisionKind::BlockTarget, VIPER),
            THEM.chooses(DecisionKind::Blocker, GUARD),
            THEM.chooses(DecisionKind::DamageDivision, SAMBAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, GUARD, 1),
            TO_END,
            stack(1),
        ]),
    Scenario::new("Rith makes a Dragon after a planeswalker is dealt more damage than its loyalty")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, RESTING_RITH)
        .permanents(
            P1,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 2)],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(WALKER),
            Resolve,
            TO_END,
            stack(1),
        ]),
    Scenario::new("Rith makes nothing after a planeswalker is dealt damage equal to its loyalty")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, RESTING_RITH)
        .permanents(
            P1,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 3)],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(WALKER),
            Resolve,
            TO_END,
            stack(0),
        ]),
];

/// "If this ability has been activated four or more times this turn, sacrifice this creature at the
/// beginning of the next end step." The ability counts those still on the stack
/// ([CR 602.2]): "To activate an ability is to put it onto the stack and pay its costs".
///
/// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
const ACTIVATED: &[Scenario] = &[
    Scenario::new("Dragon Whelp stays after three activations")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, RESTING_WHELP)
        .actions(&[
            ME.activates(WHELP, 0),
            Resolve,
            ME.activates(WHELP, 0),
            Resolve,
            ME.activates(WHELP, 0),
            Resolve,
            ME.pt(WHELP, 5, 3),
            TO_END,
            stack(0),
            ME.controls(WHELP, 1),
        ]),
    Scenario::new("Dragon Whelp's fourth activation has it sacrificed")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, RESTING_WHELP)
        .actions(&[
            ME.activates(WHELP, 0),
            Resolve,
            ME.activates(WHELP, 0),
            Resolve,
            ME.activates(WHELP, 0),
            Resolve,
            ME.activates(WHELP, 0),
            Resolve,
            ME.pt(WHELP, 6, 3),
            TO_END,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, WHELP, 1),
        ]),
    Scenario::new("Dragon Whelp's abilities count one another on the stack")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, RESTING_WHELP)
        .actions(&[
            ME.activates(WHELP, 0),
            ME.activates(WHELP, 0),
            ME.activates(WHELP, 0),
            ME.activates(WHELP, 0),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            TO_END,
            // Each of the four was activated by then.
            stack(4),
            Resolve,
            ME.has(Zone::Graveyard, WHELP, 1),
        ]),
];

/// "Whenever you attack this turn, Jaya deals damage equal to the number of attacking creatures to
/// that creature": it triggers each time ([CR 603.7b]): "A delayed triggered ability will trigger
/// only once—the next time its trigger event occurs—unless it has a stated duration, such as “this
/// turn.”"
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
const ATTACKS_LATER: &[Scenario] = &[
    Scenario::new("Jaya deals the chosen creature damage for each attacker")
        .battlefield(P0, &[SAMBAR, WATCHWOLF])
        .permanents(
            P0,
            &[Permanent::new(JAYA).counters(CounterKind::Loyalty, 4)],
        )
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            ME.activates(JAYA, CHOOSE_TARGET),
            ME.targets(BEARS),
            Resolve,
            ME.has_loyalty(JAYA, 2),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SAMBAR),
            ME.attacks_with(WATCHWOLF),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(SAMBAR, 1),
        ]),
    Scenario::new("Jaya's ability triggers in each combat of the turn")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[WATCHWOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(JAYA).counters(CounterKind::Loyalty, 4)],
        )
        // Tapped, so that nothing asks whether it blocks.
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[ASSAULT])
        .actions(&[
            ME.activates(JAYA, CHOOSE_TARGET),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GUARDIAN, ENLISTED),
    (BALOTH, ENLIST_MERGED),
    (CONSCRIPT, DIED_UNDER),
    (RITH, EXCESS),
    (WHELP, ACTIVATED),
    (JAYA, ATTACKS_LATER),
];
