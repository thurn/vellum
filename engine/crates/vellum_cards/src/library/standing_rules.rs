//! Standing rules and permissions: what a static ability says of untap steps, of spells' costs and
//! timing, of triggered abilities and of the cards its permanent exiled
//! ([CR 604.1](https://yawgatog.com/resources/magic-rules/#R6041)), and the restriction that comes
//! with an added combat phase.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WATERSKIN: &str = names::BENDERS_WATERSKIN;
const BUMI: &str = names::BUMI_UNLEASHED;
const MOMO: &str = names::MOMO_FRIENDLY_FLIER;
const KATARA: &str = names::KATARA_THE_FEARLESS;
const VOCALIST: &str = names::STARFIELD_VOCALIST;
const WARDEN: &str = names::SOUL_WARDEN;
const PRIDEMATE: &str = names::AJANIS_PRIDEMATE;
const SERPENT: &str = names::SERPENT_OF_THE_PASS;
const AZULA: &str = names::AZULA_CUNNING_USURPER;
const WEFTWALKING: &str = names::WEFTWALKING;
const BALOTH: &str = names::FRENZIED_BALOTH;
const FLASH: &str = props::FLASH_CREATURE.card;
const CROW: &str = names::STORM_CROW;
const REINFORCEMENTS: &str = names::INVASION_REINFORCEMENTS;
/// The 1/1 token that Invasion Reinforcements creates.
const ALLY: &str = "Ally Token";
const LESSON: &str = names::EARTHBENDING_LESSON;
const GROUND: &str = props::VANILLA.card;
const GREEN: &str = props::GREEN_CREATURE.card;
const SPELL: &str = props::SORCERY.card;
const INSTANT: &str = props::REMOVAL.card;

/// "Untap this artifact during each other player's untap step.": it untaps with the active
/// player's permanents ([CR 502.3]), and its controller's other permanents stay tapped.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
pub const UNTAPS_WITH_OPPONENTS: &[Scenario] =
    &[
        Scenario::new("an artifact untaps during another player's untap step")
            .at(1, P0, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(WATERSKIN).tapped(),
                    Permanent::new(names::ISLAND).tapped(),
                ],
            )
            .permanents(P1, &[Permanent::new(names::FOREST).tapped()])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                ME.tapped(WATERSKIN, 0),
                ME.tapped(names::ISLAND, 1),
                THEM.tapped(names::FOREST, 0),
            ]),
    ];

/// "Only land creatures can attack during that combat phase.": the restriction
/// ([CR 508.1c]) is of the combat phase that came with it ([CR 500.8]) and of no other.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
pub const RESTRICTED_COMBAT: &[Scenario] = &[
    Scenario::new("only a land creature can attack in the added combat phase")
        .interaction(&[names::MUTAVAULT])
        .permanents(
            P0,
            &[
                Permanent::new(BUMI),
                Permanent::new(GROUND),
                Permanent::new(names::MUTAVAULT),
                Permanent::new(names::FOREST).tapped(),
            ],
        )
        .permanents(P1, &[Permanent::new(names::ISLAND).tapped()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUMI),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(15),
            Resolve,
            ME.tapped(names::FOREST, 0),
            THEM.tapped(names::ISLAND, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.activates(names::MUTAVAULT, 1),
            Resolve,
            ME.passes(),
            // Mutavault, or no attacker: the untapped creature that is no land can't attack.
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(names::MUTAVAULT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
        ]),
    Scenario::new("a later combat phase of the turn is unrestricted")
        .interaction(&[names::RELENTLESS_ASSAULT])
        .battlefield(
            P0,
            &[
                BUMI,
                GROUND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::RELENTLESS_ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUMI),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.casts(names::RELENTLESS_ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
        ]),
];

/// "The first non-Lemur creature spell with flying you cast during each of your turns costs {1}
/// less to cast.": one spell of the turn ([CR 601.2f]), counted from the turn's beginning.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const FIRST_MATCHING_SPELL: &[Scenario] = &[
    Scenario::new("only the first matching spell of the turn costs less")
        .interaction(&[CROW])
        .battlefield(P0, &[MOMO, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[CROW, CROW])
        .actions(&[
            ME.casts(CROW),
            Resolve,
            ME.tapped(names::ISLAND, 1),
            Resolve,
            ME.casts(CROW),
            Resolve,
            ME.tapped(names::ISLAND, 3),
        ]),
    Scenario::new("a matching spell cast before the permanent arrived was the first")
        .interaction(&[CROW])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[CROW, MOMO, CROW])
        .actions(&[
            ME.casts(CROW),
            Resolve,
            ME.tapped(names::ISLAND, 2),
            ME.casts(MOMO),
            Resolve,
            ME.casts(CROW),
            Resolve,
            ME.tapped(names::ISLAND, 4),
        ]),
];

/// "If a triggered ability of an Ally you control triggers, that ability triggers an additional
/// time." ([CR 603.2d]). Each time is a separate object on the stack.
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
pub const TRIGGERS_AGAIN: &[Scenario] = &[
    Scenario::new("an Ally's enters ability triggers twice")
        .interaction(&[REINFORCEMENTS])
        .battlefield(P0, &[KATARA, names::PLAINS, names::PLAINS])
        .hand(P0, &[REINFORCEMENTS])
        .actions(&[
            ME.casts(REINFORCEMENTS),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.controls(ALLY, 2),
        ]),
    Scenario::new("an Ally's dies ability triggers twice too")
        .interaction(&[names::PRETENDING_POXBEARERS, names::LIGHTNING_BOLT])
        .battlefield(P0, &[KATARA, names::PRETENDING_POXBEARERS, names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(names::PRETENDING_POXBEARERS),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.controls(ALLY, 2),
        ]),
    Scenario::new("an opponent's Ally triggers once")
        .interaction(&[REINFORCEMENTS])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KATARA])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[REINFORCEMENTS])
        .actions(&[
            THEM.casts(REINFORCEMENTS),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(ALLY, 1),
        ]),
];

/// "If a permanent entering the battlefield causes a triggered ability of a permanent you control
/// to trigger, that ability triggers an additional time." ([CR 603.2d]). Any player's permanent
/// entering counts, and a trigger with another cause triggers once.
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
pub const ENTERING_TRIGGERS_AGAIN: &[Scenario] = &[
    Scenario::new("an opponent's creature entering triggers an ability twice")
        .interaction(&[WARDEN])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[VOCALIST, WARDEN])
        .battlefield(P1, &[WARDEN, names::FOREST, names::FOREST])
        .hand(P1, &[GREEN])
        .actions(&[
            THEM.casts(GREEN),
            Resolve,
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.life(22),
            THEM.life(21),
        ]),
    Scenario::new("each permanent that says so adds one trigger")
        .interaction(&[WARDEN])
        .battlefield(
            P0,
            &[VOCALIST, VOCALIST, WARDEN, names::FOREST, names::FOREST],
        )
        .hand(P0, &[GREEN])
        .actions(&[
            ME.casts(GREEN),
            Resolve,
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.life(23),
        ]),
    Scenario::new("a permanent that says so counts its own entering, and only entering")
        .interaction(&[WARDEN, PRIDEMATE])
        .battlefield(
            P0,
            &[
                WARDEN,
                PRIDEMATE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[VOCALIST])
        .actions(&[
            ME.casts(VOCALIST),
            Resolve,
            stack(2),
            Resolve,
            // The life gained triggers the other creature once.
            stack(2),
            Resolve,
            ME.pt(PRIDEMATE, 3, 3),
            Resolve,
            Resolve,
            ME.life(22),
            ME.pt(PRIDEMATE, 4, 4),
        ]),
];

/// "If there are three or more Lesson cards in your graveyard, you may cast this spell as though
/// it had flash." ([CR 702.8a]).
///
/// [CR 702.8a]: https://yawgatog.com/resources/magic-rules/#R7028a
pub const FLASH_WHILE_A_CONDITION_HOLDS: &[Scenario] = &[
    Scenario::new("a creature spell is cast on the opponent's turn while its condition holds")
        .interaction(&[LESSON])
        .at(1, P1, TurnStep::End)
        .battlefield(P0, &[names::ISLAND; 7])
        .battlefield(P1, &[GROUND])
        // The instant keeps the caster choosing while the Serpent is on the stack.
        .hand(P0, &[SERPENT, INSTANT])
        // The creature and the land lower no cost.
        .graveyard(P0, &[LESSON, LESSON, LESSON, GROUND, names::FOREST])
        .actions(&[
            ME.casts(SERPENT),
            ME.tapped(names::ISLAND, 4),
            Resolve,
            ME.controls(SERPENT, 1),
        ]),
    Scenario::new("without its condition a creature spell keeps sorcery timing")
        .interaction(&[LESSON])
        .at(1, P1, TurnStep::End)
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[GROUND])
        .hand(P0, &[SERPENT, INSTANT])
        .graveyard(P0, &[LESSON, LESSON])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            // Passing, or the instant: two Lessons are not three.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// "During your turn, you may cast cards exiled with Azula and you may cast them as though they
/// had flash. Mana of any type can be spent to cast those spells." ([CR 601.3], [CR 609.4b]).
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
pub const CASTS_WHAT_IT_EXILED: &[Scenario] = &[
    EXILES_TWO
        .titled("a card exiled with a permanent is cast for mana of any type")
        .actions(&[
            ME.casts(AZULA),
            Resolve,
            Resolve,
            THEM.picks(GREEN),
            THEM.has(Zone::Exile, GROUND, 1),
            THEM.has(Zone::Exile, GREEN, 1),
            THEM.has(Zone::Graveyard, SPELL, 1),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(GREEN),
            Resolve,
            ME.controls(GREEN, 1),
            THEM.has(Zone::Exile, GROUND, 1),
        ]),
    EXILES_TWO
        .titled("a creature card exiled with a permanent is cast in its controller's upkeep")
        .actions(&[
            ME.casts(AZULA),
            Resolve,
            Resolve,
            THEM.picks(GREEN),
            advance_to(3, TurnStep::Upkeep),
            ME.casts(GREEN),
            Resolve,
            ME.controls(GREEN, 1),
        ]),
];

/// Azula, cast against a creature and two nonland cards in a graveyard, with no green mana for
/// the green creature card among them.
const EXILES_TWO: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::ISLAND,
        ],
    )
    .battlefield(P1, &[GROUND])
    .hand(P0, &[AZULA])
    .graveyard(P1, &[GREEN, SPELL, names::ISLAND])
    .library(P0, &[names::SWAMP; 3])
    .library(P1, &[names::ISLAND; 3]);

/// `player` casts `card` without paying its mana cost.
const fn free(player: vellum_card::Seat, card: &'static str) -> Action {
    Action::Cast {
        player,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

/// "The first spell each player casts during each of their turns may be cast without paying its
/// mana cost.": an alternative cost ([CR 118.9]) for the first spell alone, counted from the turn's
/// beginning, whatever was paid for it, and only on the caster's own turn.
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
pub const FIRST_SPELL_FREE: &[Scenario] = &[
    Scenario::new("only the first spell of the turn is free")
        .battlefield(P0, &[WEFTWALKING, names::FOREST, names::FOREST])
        .hand(P0, &[GREEN, GREEN])
        .actions(&[
            free(P0, GREEN),
            Resolve,
            ME.controls(GREEN, 1),
            ME.tapped(names::FOREST, 0),
            // Passing, or paying for the second.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(GREEN),
            Resolve,
            ME.tapped(names::FOREST, 2),
        ]),
    Scenario::new("a spell cast before Weftwalking arrived was the first")
        .interaction(&[names::SHOW_AND_TELL])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::SHOW_AND_TELL, WEFTWALKING, GROUND])
        .actions(&[
            ME.casts(names::SHOW_AND_TELL),
            Resolve,
            ME.picks_up_to(WEFTWALKING),
            // It was not cast, so its ability doesn't trigger.
            stack(0),
            ME.has_cards(Zone::Hand, 1),
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(GROUND),
            Resolve,
            ME.tapped(names::ISLAND, 5),
        ]),
    Scenario::new("an opponent's first spell is free on their turn, and yours is not")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WEFTWALKING, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[FLASH])
        .hand(P1, &[GREEN])
        .actions(&[
            free(P1, GREEN),
            // Passing, or paying for the creature with flash.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(FLASH),
            ME.tapped(names::SWAMP, 3),
            Resolve,
            THEM.controls(GREEN, 1),
            ME.controls(FLASH, 1),
        ]),
];

/// "Combat damage can't be prevented." ([CR 615.12]): a prevention effect stops no combat damage,
/// whoever's it is, and still prevents other damage.
///
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
pub const COMBAT_DAMAGE_UNPREVENTABLE: &[Scenario] = &[
    Scenario::new("a prevention effect stops no combat damage")
        .interaction(&[names::MAZE_OF_ITH])
        .battlefield(P0, &[BALOTH, GREEN])
        .battlefield(P1, &[names::MAZE_OF_ITH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GREEN),
            ME.done_attacking(),
            THEM.activates(names::MAZE_OF_ITH, 0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(GREEN, 0),
            THEM.life(18),
        ]),
    Scenario::new("damage from a spell can still be prevented")
        .interaction(&[names::SAMITE_HEALER, names::LIGHTNING_BOLT])
        .battlefield(P0, &[BALOTH, names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[names::SAMITE_HEALER])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            THEM.activates(names::SAMITE_HEALER, 0),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

const VIRTUE: &str = names::ABSOLUTE_VIRTUE;

/// "You have protection from each of your opponents." ([CR 702.16k]): damage from the sources an
/// opponent controls is prevented and their spells can't target the player, though their
/// creatures may attack. The player's own spells still deal them damage.
///
/// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
pub const PROTECTION_FROM_OPPONENTS: &[Scenario] = &[
    Scenario::new("an opponent's attack and spell deal no damage to Absolute Virtue's controller")
        .interaction(&[names::FLAME_RIFT])
        .battlefield(P0, &[GROUND, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::FLAME_RIFT])
        .permanents(P1, &[Permanent::new(VIRTUE).tapped()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.casts(names::FLAME_RIFT),
            Resolve,
            THEM.life(20),
            ME.life(16),
        ]),
    Scenario::new("Absolute Virtue's controller is dealt damage by their own spell")
        .interaction(&[names::FLAME_RIFT])
        .battlefield(P0, &[VIRTUE, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::FLAME_RIFT])
        .actions(&[
            ME.casts(names::FLAME_RIFT),
            Resolve,
            ME.life(16),
            THEM.life(16),
        ]),
    Scenario::new("an opponent's spell can't target Absolute Virtue's controller")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[VIRTUE])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            // The caster and the creature.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(VIRTUE),
            Resolve,
            THEM.life(20),
            THEM.controls(VIRTUE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WATERSKIN, UNTAPS_WITH_OPPONENTS),
    (BUMI, RESTRICTED_COMBAT),
    (VIRTUE, PROTECTION_FROM_OPPONENTS),
    (MOMO, FIRST_MATCHING_SPELL),
    (WEFTWALKING, FIRST_SPELL_FREE),
    (BALOTH, COMBAT_DAMAGE_UNPREVENTABLE),
    (KATARA, TRIGGERS_AGAIN),
    (VOCALIST, ENTERING_TRIGGERS_AGAIN),
    (SERPENT, FLASH_WHILE_A_CONDITION_HOLDS),
    (AZULA, CASTS_WHAT_IT_EXILED),
];
