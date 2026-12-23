//! Rules-library scenarios for permissions to cast a card from outside the hand, and what pays
//! for the spell: from the graveyard for an additional cost, from exile with mana of any type or
//! with mana kept for it, from the top of a library for life, and until the same creature exiles
//! another card.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SYMBIOSIS: &str = names::ALIEN_SYMBIOSIS;
const BLACK_CAT: &str = names::BLACK_CAT_CUNNING_THIEF;
const GWENOM: &str = names::GWENOM_REMORSELESS;
const WEB_WATCH: &str = names::INTERDIMENSIONAL_WEB_WATCH;
const FOES: &str = names::SUPERIOR_FOES_OF_SPIDER_MAN;

/// A {1}{U} creature with no abilities.
const CREATURE: &str = props::VANILLA.card;
/// A {3}{U} creature with no abilities, whose mana value makes Superior Foes of Spider-Man
/// trigger.
const FOUR: &str = names::GIANT_OCTOPUS;

/// "You may cast this card from your graveyard by discarding a card in addition to paying its
/// other costs" ([CR 118.8](https://yawgatog.com/resources/magic-rules/#R1188)): the mana cost
/// is paid too, and nothing exiles the card afterwards, so it is in the graveyard again once
/// the creature it enchants has left.
pub const FROM_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new("Alien Symbiosis is cast from the graveyard for its cost and a discard")
            .graveyard(P0, &[SYMBIOSIS])
            .hand(P0, &[names::ISLAND])
            .battlefield(P0, &[CREATURE, names::SWAMP, names::SWAMP])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SYMBIOSIS,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.has(Zone::Graveyard, names::ISLAND, 1),
                Resolve,
                ME.controls(SYMBIOSIS, 1),
                ME.pt(CREATURE, 3, 2),
                ME.tapped(names::SWAMP, 2),
            ]),
    ];

/// "Look at the top nine cards of target opponent's library, exile two of them face down, then
/// put the rest on the bottom of their library in a random order. You may play the exiled cards
/// for as long as they remain exiled. Mana of any type can be spent to cast spells this way."
/// The creature's {U} is paid with black mana
/// ([CR 609.4b](https://yawgatog.com/resources/magic-rules/#R6094b)).
pub const ANY_TYPE: &[Scenario] = &[
    Scenario::new("Black Cat plays a land and casts a blue spell with black mana from exile")
        .hand(P0, &[BLACK_CAT])
        .battlefield(P0, &[names::SWAMP; 7])
        .library(
            P1,
            &[
                CREATURE,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(BLACK_CAT),
            Resolve,
            Resolve,
            ME.picks(CREATURE),
            ME.picks(names::MOUNTAIN),
            THEM.has_cards(Zone::Exile, 2),
            THEM.has_cards(Zone::Library, 8),
            THEM.library_top(&[names::FOREST]),
            ME.plays(names::MOUNTAIN),
            ME.casts(CREATURE),
            Resolve,
            ME.controls(names::MOUNTAIN, 1),
            ME.controls(CREATURE, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Black Cat exiles the one card left in the library")
        .hand(P0, &[BLACK_CAT])
        .battlefield(P0, &[names::SWAMP; 5])
        .library(P1, &[CREATURE])
        .actions(&[
            ME.casts(BLACK_CAT),
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            THEM.has_cards(Zone::Library, 0),
        ]),
];

/// "Until end of turn, you may look at the top card of your library any time and you may play
/// cards from the top of your library. If you cast a spell this way, pay life equal to its mana
/// value rather than pay its mana cost." An alternative cost
/// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)): the player controls no
/// land. The permission lasts though Gwenom has left the battlefield, and ends with the turn.
pub const FOR_LIFE: &[Scenario] =
    &[
        Scenario::new(
            "Gwenom's attack lets a land and a spell be played from the library for life",
        )
        .battlefield(P0, &[GWENOM])
        .library(P1, &[names::ISLAND; 4])
        .library(P0, &[names::SWAMP, CREATURE, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.attacks_with(GWENOM),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            // Four combat damage, and lifelink.
            THEM.life(16),
            ME.life(24),
            ME.plays(names::SWAMP),
            Action::Cast {
                player: P0,
                card: CREATURE,
                face: FaceIx::FRONT,
                costs: Castings::FREE,
            },
            ME.life(22),
            Resolve,
            ME.controls(CREATURE, 1),
            ME.tapped(names::SWAMP, 0),
            ME.library_top(&[names::PLAINS, names::PLAINS]),
        ]),
    ];

/// "Spend this mana only to cast spells from exile"
/// ([CR 106.6](https://yawgatog.com/resources/magic-rules/#R1066)): the artifact's two mana, of
/// two colors, pay for the exiled {1}{U} creature.
pub const FROM_EXILE: &[Scenario] = &[
    Scenario::new("Interdimensional Web Watch pays for a spell it exiled")
        .hand(P0, &[WEB_WATCH])
        .battlefield(P0, &[names::PLAINS; 4])
        .library(P0, &[CREATURE, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(WEB_WATCH),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, CREATURE, 1),
            ME.has(Zone::Exile, names::ISLAND, 1),
            ME.casts(CREATURE),
            ME.tapped(WEB_WATCH, 1),
            Resolve,
            ME.controls(CREATURE, 1),
        ]),
    Scenario::new("Interdimensional Web Watch can't pay for a spell cast from the hand")
        .hand(P0, &[CREATURE, props::ARTIFACT.card])
        .battlefield(P0, &[WEB_WATCH, names::PLAINS])
        .actions(&[
            // To pass, or cast the {W} artifact with the Plains.
            ME.deciding(vellum_engine::DecisionKind::Priority, 2),
        ]),
];

/// "You may play that card until you exile another card with this creature": the second card
/// exiled ends the permission to play the first
/// ([CR 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a)).
pub const UNTIL_ANOTHER: &[Scenario] =
    &[
        Scenario::new("Superior Foes of Spider-Man's second card ends the first one's permission")
            .hand(P0, &[FOUR, FOUR])
            .battlefield(
                P0,
                &[
                    FOES,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .library(P0, &[names::SWAMP, names::MOUNTAIN, names::PLAINS])
            .actions(&[
                ME.casts(FOUR),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, names::SWAMP, 1),
                Resolve,
                ME.casts(FOUR),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, names::MOUNTAIN, 1),
                Resolve,
                ME.plays(names::MOUNTAIN),
                ME.controls(names::MOUNTAIN, 1),
                ME.has(Zone::Exile, names::SWAMP, 1),
            ]),
    ];

const SEIFER: &str = names::SEIFER_ALMASY;
const QUISTIS: &str = names::QUISTIS_TREPE;
const RENO: &str = names::RENO_AND_RUDE;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;

/// "You may cast target instant or sorcery card with mana value 3 or less from your graveyard
/// without paying its mana cost. If that spell would be put into your graveyard, exile it
/// instead" ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): the spell is
/// exiled as it resolves, and as it is countered.
pub const OFFERED_FREE: &[Scenario] = &[
    Scenario::new("Seifer Almasy casts a sorcery from the graveyard, which is then exiled")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[SEIFER])
        .graveyard(P0, &[DIVINATION])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SEIFER),
            Resolve,
            advance_to(1, TurnStep::FirstStrikeDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
            ME.has(Zone::Exile, DIVINATION, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    Scenario::new("A spell Seifer Almasy casts from the graveyard is exiled when it is countered")
        .interaction(&[DIVINATION, names::COUNTERSPELL])
        .battlefield(P0, &[SEIFER])
        .graveyard(P0, &[DIVINATION])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SEIFER),
            Resolve,
            advance_to(1, TurnStep::FirstStrikeDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            THEM.casts(names::COUNTERSPELL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has(Zone::Exile, DIVINATION, 1),
        ]),
];

/// "You may cast target instant or sorcery card from a graveyard, and mana of any type can be
/// spent to cast that spell" ([CR 609.4b](https://yawgatog.com/resources/magic-rules/#R6094b)):
/// blue mana pays for the red spell, which goes to its owner's exile.
pub const OFFERED_FOR_ANY_TYPE: &[Scenario] = &[
    Scenario::new("Quistis Trepe casts an opponent's red instant with blue mana")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[QUISTIS])
        .graveyard(P1, &[BOLT])
        .actions(&[
            ME.casts(QUISTIS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.tapped(names::ISLAND, 4),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("Quistis Trepe casts nothing without the mana to pay for it")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::ISLAND; 3])
        .hand(P0, &[QUISTIS])
        .graveyard(P1, &[BOLT])
        .actions(&[
            ME.casts(QUISTIS),
            Resolve,
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// "Exile the top card of that player's library. Then you may sacrifice another creature or
/// artifact. If you do, you may play the exiled card this turn, and mana of any type can be spent
/// to cast it": the permission is about the exiled card, not the permanent sacrificed after it.
pub const FOR_A_SACRIFICE: &[Scenario] = &[
    Scenario::new("Reno and Rude play the exiled card with black mana after a sacrifice")
        .battlefield(
            P0,
            &[RENO, names::GIANT_OCTOPUS, names::SWAMP, names::SWAMP],
        )
        .library(P1, &[CREATURE, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RENO),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, names::GIANT_OCTOPUS, 1),
            THEM.has(Zone::Exile, CREATURE, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(CREATURE),
            Resolve,
            ME.controls(CREATURE, 1),
        ]),
    Scenario::new("Reno and Rude offer the sacrifice when no card was exiled")
        .battlefield(P0, &[RENO, names::GIANT_OCTOPUS])
        .library(P1, &[])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RENO),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, names::GIANT_OCTOPUS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SYMBIOSIS, FROM_GRAVEYARD),
    (BLACK_CAT, ANY_TYPE),
    (GWENOM, FOR_LIFE),
    (WEB_WATCH, FROM_EXILE),
    (FOES, UNTIL_ANOTHER),
    (SEIFER, OFFERED_FREE),
    (QUISTIS, OFFERED_FOR_ANY_TYPE),
    (RENO, FOR_A_SACRIFICE),
];
