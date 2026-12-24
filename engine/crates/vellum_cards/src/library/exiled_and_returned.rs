//! A permanent that returns as something else, the cards exiled with a permanent, and damage
//! prevented for cards milled.

use vellum_card::{Castings, CounterKind, FaceIx, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names::{
    AZULA_CUNNING_USURPER, CONTROL_MAGIC, DIABOLIC_EDICT, ENDURING_COURAGE, FEAR_OF_ABDUCTION,
    FOREST, FRENZIED_BALOTH, FURNACE_OF_RATH, GHOST_VACUUM, GRIZZLY_BEARS, HILL_GIANT, ISLAND,
    LIGHTNING_BOLT, MIND_ROT, MIRAGE_MIRROR, MOUNTAIN, MURDER, NATURALIZE, PLAINS, RAISE_THE_ALARM,
    SOUL_WARDEN, SWAMP, THE_MINDSKINNER, VALGAVOTH_TERROR_EATER,
};

const VALGAVOTH: &str = VALGAVOTH_TERROR_EATER;

/// Casts `card` for the life the permission asks rather than for its mana cost.
const fn for_life(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

/// "When this dies, if it was a creature, return it to the battlefield under its owner's control.
/// It's an enchantment." It is never on the battlefield as a creature
/// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)).
pub const RETURNED_AS_AN_ENCHANTMENT: &[Scenario] = &[
    Scenario::new("a creature that dies returns as an enchantment that is no creature")
        .interaction(&[LIGHTNING_BOLT, SOUL_WARDEN])
        .battlefield(P0, &[ENDURING_COURAGE, SOUL_WARDEN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(ENDURING_COURAGE),
            Resolve,
            stack(1),
            ME.has(Zone::Graveyard, ENDURING_COURAGE, 1),
            Resolve,
            ME.controls(ENDURING_COURAGE, 1),
            ME.creature(ENDURING_COURAGE, false),
            ME.has_subtype(ENDURING_COURAGE, Subtype::Glimmer, false),
            // Soul Warden saw no creature enter.
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("the enchantment it returned as keeps its abilities and doesn't return again")
        .interaction(&[LIGHTNING_BOLT, NATURALIZE])
        .battlefield(
            P0,
            &[ENDURING_COURAGE, MOUNTAIN, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, NATURALIZE])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(ENDURING_COURAGE),
            Resolve,
            Resolve,
            ME.casts(GRIZZLY_BEARS),
            Resolve,
            Resolve,
            ME.pt(GRIZZLY_BEARS, 4, 2),
            ME.casts(NATURALIZE),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, ENDURING_COURAGE, 1),
        ]),
    Scenario::new("it returns under the control of its owner")
        .interaction(&[MURDER, CONTROL_MAGIC])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[ENDURING_COURAGE])
        .hand(P0, &[MURDER, CONTROL_MAGIC])
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.controls(ENDURING_COURAGE, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            THEM.controls(ENDURING_COURAGE, 1),
            THEM.creature(ENDURING_COURAGE, false),
        ]),
    // The ruling: "If a nontoken permanent that's a copy of Enduring Courage dies while it's a
    // creature, it will return to the battlefield as an enchantment ... It won't have any card
    // types other than enchantment." The card in the graveyard is an artifact card that is no
    // creature card.
    Scenario::new("an artifact that died as a copy of the creature returns as an enchantment")
        .interaction(&[MIRAGE_MIRROR, DIABOLIC_EDICT])
        .battlefield(P0, &[MIRAGE_MIRROR, ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[ENDURING_COURAGE])
        .hand(P0, &[DIABOLIC_EDICT])
        .actions(&[
            ME.activates(MIRAGE_MIRROR, 0),
            ME.targets(ENDURING_COURAGE),
            Resolve,
            ME.casts(DIABOLIC_EDICT),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, MIRAGE_MIRROR, 1),
            Resolve,
            ME.controls(MIRAGE_MIRROR, 1),
            ME.creature(MIRAGE_MIRROR, false),
        ]),
];

/// "Put each creature card exiled with this artifact onto the battlefield under your control with
/// a flying counter on it. Each of them is a 1/1 Spirit in addition to its other types."
pub const RETURNED_AS_SPIRITS: &[Scenario] = &[
    Scenario::new("each creature card exiled with it is a 1/1 Spirit with a flying counter")
        .interaction(&[HILL_GIANT])
        .battlefield(P0, &[ISLAND; 6])
        .permanents(
            P0,
            &[Permanent::new(GHOST_VACUUM).exiled_with(&[GRIZZLY_BEARS, HILL_GIANT, PLAINS])],
        )
        .actions(&[
            ME.activates(GHOST_VACUUM, 1),
            Resolve,
            ME.pt(GRIZZLY_BEARS, 1, 1),
            ME.pt(HILL_GIANT, 1, 1),
            ME.has_subtype(GRIZZLY_BEARS, Subtype::Bear, true),
            ME.has_subtype(GRIZZLY_BEARS, Subtype::Spirit, true),
            ME.counters(GRIZZLY_BEARS, CounterKind::Flying, 1),
            ME.has(Zone::Exile, PLAINS, 1),
        ]),
    Scenario::new("a card it exiles from an opponent's graveyard comes back under your control")
        .battlefield(
            P0,
            &[GHOST_VACUUM, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(GHOST_VACUUM, 0),
            Resolve,
            THEM.has(Zone::Exile, GRIZZLY_BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(GHOST_VACUUM, 1),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            ME.pt(GRIZZLY_BEARS, 1, 1),
        ]),
];

/// "If a source you control would deal damage to an opponent, prevent that damage and each
/// opponent mills that many cards"
/// ([CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155)).
pub const PREVENTED_FOR_MILL: &[Scenario] = &[
    Scenario::new("combat damage of two attackers is prevented and milled as one total")
        .battlefield(P0, &[THE_MINDSKINNER, GRIZZLY_BEARS])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THE_MINDSKINNER),
            ME.attacks_with(GRIZZLY_BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            THEM.has(Zone::Graveyard, ISLAND, 12),
        ]),
    Scenario::new("noncombat damage to an opponent is milled and damage to you is dealt")
        .interaction(&[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_MINDSKINNER, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, ISLAND, 3),
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
            THEM.has(Zone::Graveyard, ISLAND, 3),
        ]),
    // CR 615.12: "Those effects won’t prevent any damage, but any additional effects they have
    // will take place."
    Scenario::new("damage that can't be prevented is dealt, and the cards are milled")
        .interaction(&[FRENZIED_BALOTH])
        .battlefield(P0, &[THE_MINDSKINNER, FRENZIED_BALOTH])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FRENZIED_BALOTH),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
            THEM.has(Zone::Graveyard, ISLAND, 3),
        ]),
    Scenario::new("the player who would be dealt doubled damage prevents it first")
        .interaction(&[LIGHTNING_BOLT, FURNACE_OF_RATH])
        .battlefield(P0, &[THE_MINDSKINNER, FURNACE_OF_RATH, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(THE_MINDSKINNER),
            THEM.life(20),
            THEM.has(Zone::Graveyard, ISLAND, 3),
        ]),
    Scenario::new("each opponent mills for damage to one of them")
        .seats(3)
        .interaction(&[LIGHTNING_BOLT])
        .battlefield(P0, &[THE_MINDSKINNER, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P1, &[ISLAND; 5])
        .library(P2, &[PLAINS; 5])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, ISLAND, 3),
            Player(P2).has(Zone::Graveyard, PLAINS, 3),
            ME.has_cards(Zone::Graveyard, 1),
        ]),
];

/// "If a card you didn't control would be put into an opponent's graveyard from anywhere, exile it
/// instead. During your turn, you may play cards exiled with this. If you cast a spell this way,
/// pay life equal to its mana value rather than pay its mana cost."
pub const EXILED_TO_PLAY: &[Scenario] = &[
    Scenario::new("a creature that would die is exiled and cast for life")
        .interaction(&[MURDER])
        .battlefield(P0, &[VALGAVOTH, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            THEM.has(Zone::Exile, GRIZZLY_BEARS, 1),
            THEM.has_cards(Zone::Graveyard, 0),
            for_life(GRIZZLY_BEARS),
            ME.life(18),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("cards discarded and resolved spells are exiled, and a land of them is played")
        .interaction(&[MIND_ROT, LIGHTNING_BOLT])
        .battlefield(P0, &[VALGAVOTH, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[MIND_ROT])
        .hand(P1, &[MOUNTAIN, PLAINS, LIGHTNING_BOLT])
        .actions(&[
            ME.casts(MIND_ROT),
            ME.targets_player(THEM),
            THEM.casts(LIGHTNING_BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            THEM.has(Zone::Exile, LIGHTNING_BOLT, 1),
            Resolve,
            THEM.picks(MOUNTAIN),
            THEM.has_cards(Zone::Hand, 0),
            THEM.has(Zone::Exile, MOUNTAIN, 1),
            THEM.has(Zone::Exile, PLAINS, 1),
            ME.has(Zone::Graveyard, MIND_ROT, 1),
            ME.plays(PLAINS),
            ME.controls(PLAINS, 1),
            for_life(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            ME.life(16),
            Resolve,
            THEM.life(17),
            // You controlled the spell as it resolved, so it goes to its owner's graveyard.
            THEM.has(Zone::Graveyard, LIGHTNING_BOLT, 1),
        ]),
    Scenario::new("a creature of an opponent's that you controlled goes to the graveyard")
        .interaction(&[MURDER, CONTROL_MAGIC])
        .battlefield(
            P0,
            &[
                VALGAVOTH, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, CONTROL_MAGIC])
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            ME.casts(MURDER),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, GRIZZLY_BEARS, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("a spell that costs more life than you have is not offered")
        .interaction(&[HILL_GIANT])
        .life(P0, 3)
        .permanents(
            P0,
            &[Permanent::new(VALGAVOTH).exiled_with(&[GRIZZLY_BEARS, HILL_GIANT])],
        )
        .actions(&[
            // Passing and casting Grizzly Bears, and not Hill Giant for 4 life.
            ME.deciding(DecisionKind::Priority, 2),
            for_life(GRIZZLY_BEARS),
            ME.life(1),
        ]),
    Scenario::new("a creature card is cast only at sorcery speed")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .interaction(&[LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(VALGAVOTH).exiled_with(&[GRIZZLY_BEARS])],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .actions(&[
            // Passing and casting Lightning Bolt, and not Grizzly Bears.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("a token that dies is not exiled, and its Soldiers' spell is")
        .interaction(&[RAISE_THE_ALARM, LIGHTNING_BOLT])
        .battlefield(P0, &[VALGAVOTH, MOUNTAIN])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[RAISE_THE_ALARM])
        .actions(&[
            ME.passes(),
            THEM.casts(RAISE_THE_ALARM),
            Resolve,
            THEM.has(Zone::Exile, RAISE_THE_ALARM, 1),
            ME.casts(LIGHTNING_BOLT),
            ME.targets("Soldier Token"),
            Resolve,
            THEM.controls("Soldier Token", 1),
            THEM.has_cards(Zone::Exile, 1),
            ME.has(Zone::Graveyard, LIGHTNING_BOLT, 1),
        ]),
];

/// "You may cast cards exiled with Azula" says nothing of playing a land card
/// ([CR 305.9](https://yawgatog.com/resources/magic-rules/#R3059)).
pub const EXILED_TO_CAST: &[Scenario] =
    &[
        Scenario::new("a land card exiled with a permanent that lets you cast cards is not played")
            .interaction(&[LIGHTNING_BOLT])
            .battlefield(P0, &[MOUNTAIN])
            .permanents(
                P0,
                &[Permanent::new(AZULA_CUNNING_USURPER).exiled_with(&[PLAINS, LIGHTNING_BOLT])],
            )
            .actions(&[
                // Passing and casting Lightning Bolt, and not playing Plains.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];

/// "As an additional cost to cast this spell, exile a creature you control" and "put each card
/// exiled with it into its owner's hand", linked as
/// [CR 607.2q](https://yawgatog.com/resources/magic-rules/#R6072q) says.
pub const EXILED_FOR_ITS_COST: &[Scenario] =
    &[
        Scenario::new(
            "the creature exiled for its cost and the one it exiled both return to hands",
        )
        .interaction(&[HILL_GIANT, MURDER])
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FEAR_OF_ABDUCTION, MURDER])
        .actions(&[
            ME.casts(FEAR_OF_ABDUCTION),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, HILL_GIANT, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, GRIZZLY_BEARS, 1),
            THEM.has(Zone::Hand, HILL_GIANT, 1),
        ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ENDURING_COURAGE, RETURNED_AS_AN_ENCHANTMENT),
    (GHOST_VACUUM, RETURNED_AS_SPIRITS),
    (THE_MINDSKINNER, PREVENTED_FOR_MILL),
    (VALGAVOTH, EXILED_TO_PLAY),
    (AZULA_CUNNING_USURPER, EXILED_TO_CAST),
    (FEAR_OF_ABDUCTION, EXILED_FOR_ITS_COST),
];
