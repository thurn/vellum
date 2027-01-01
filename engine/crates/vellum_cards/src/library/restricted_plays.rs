//! Permissions to play a card from a graveyard, a library or exile that ask where the card came from,
//! what kind of spell it is, or whose turn it is ([CR 601.3]): "A player can begin to cast a spell only
//! if a rule or effect allows that player to cast it". A land and a spell that share one use each turn
//! ([`vellum_card::Ability::play_one_from_graveyard_each_turn_among`]), a permission whose spells have
//! flash, one that gives its spell undaunted ([`vellum_card::CastTerms::with_undaunted`]), and a cost
//! of {0} for one spell from exile each turn.
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_card::{Castings, DecisionKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KAGHA: &str = names::KAGHA_SHADOW_ARCHDRUID;
const ELSHA: &str = names::ELSHA_OF_THE_INFINITE;
const KORLESSA: &str = names::KORLESSA_SCALE_SINGER;
const DURNAN: &str = names::DURNAN_OF_THE_YAWNING_PORTAL;
const FALDORN: &str = names::FALDORN_DREAD_WOLF_HERALD;
const CHEMISTER: &str = names::IZZET_CHEMISTER;
const MAZZY: &str = names::MAZZY_TRUESWORD_PALADIN;
const TLINCALLI: &str = names::TLINCALLI_HUNTER;

/// "Mill two cards. Draw a card." {U}
const NOTE: &str = names::MENTAL_NOTE;
/// "Target player mills two cards. Draw a card." {U}
const SCOUR: &str = names::THOUGHT_SCOUR;
/// "Return target creature card from your graveyard to your hand." {B}
const RAISE: &str = names::RAISE_DEAD;
/// "Draw two cards, then discard two cards." {U}
const STUDY: &str = names::CAREFUL_STUDY;
/// "Volcanic Hammer deals 3 damage to any target." A sorcery for {1}{R}.
const HAMMER: &str = names::VOLCANIC_HAMMER;
/// "Shock deals 2 damage to any target." An instant for {R}.
const SHOCK: &str = names::SHOCK;
/// "Play with the top card of your library revealed. You may play lands and cast spells from the top of
/// your library."
const SIGHT: &str = names::FUTURE_SIGHT;
/// "You may play lands and cast spells from the top of your library. If you cast a spell this way, pay
/// life equal to its mana value rather than pay its mana cost."
const CITADEL: &str = names::BOLASS_CITADEL;
/// "Once during each of your turns, you may cast a spell from among cards in your graveyard that were
/// milled this turn."
const RAUL: &str = names::RAUL_TROUBLE_SHOOTER;
/// "You may cast this spell as though it had flash if it targets a commander. Enchant creature.
/// Enchanted creature has indestructible." {2}{W}
const WARD: &str = names::TIMELY_WARD;
/// "Destroy all enchantments." A sorcery for {2}{G}.
const TRANQUILITY: &str = names::TRANQUILITY;
/// "Enchanted creature gets +1/+2." {W}
const STRENGTH: &str = names::HOLY_STRENGTH;
/// A 0/1 Dragon creature for {1}{R}.
const HATCHLING: &str = names::DRAGON_HATCHLING;
/// A 6/4 creature for {4}{G}{G}.
const WURM: &str = names::CRAW_WURM;
/// A 2/2 creature for {1}{G}.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A creature for {0}.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const WOLF: &str = "Wolf Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Whether player 0 is offered a cast of `card` from `zone` now.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// Kagha can't attack yet, so that no turn asks whether it does.
const KAGHA_BOARD: &[Permanent] = &[
    Permanent::new(KAGHA).sick(),
    Permanent::new(ISLAND),
    Permanent::new(ISLAND),
    Permanent::new(SWAMP),
];

const fn with_kagha(title: &'static str) -> Scenario {
    Scenario::new(title)
        .permanents(P0, KAGHA_BOARD)
        .library(P1, &[ISLAND; 4])
}

const ONE_OF_THEM: &[Scenario] = &[
    with_kagha("Kagha's milled land uses the turn's one play, so the milled creature stays")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE, NOTE])
        .library(P0, &[FOREST, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            castable(Zone::Graveyard, THOPTER, true),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            castable(Zone::Graveyard, THOPTER, false),
        ]),
    with_kagha("Kagha casts one milled creature a turn, and the other is too old on the next")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE])
        .library(P0, &[THOPTER, THOPTER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            castable(Zone::Graveyard, THOPTER, false),
            advance_to(3, TurnStep::PrecombatMain),
            castable(Zone::Graveyard, THOPTER, false),
        ]),
    with_kagha("Kagha casts no milled instant, which is no permanent spell")
        .interaction(&[SCOUR])
        .hand(P0, &[SCOUR])
        .library(P0, &[SCOUR, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(ME),
            Resolve,
            castable(Zone::Graveyard, SCOUR, false),
            castable(Zone::Graveyard, THOPTER, true),
        ]),
    with_kagha("Kagha reaches no card milled into an opponent's graveyard")
        .interaction(&[SCOUR])
        .hand(P0, &[SCOUR])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[THOPTER, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 2),
            castable(Zone::Graveyard, THOPTER, false),
        ]),
    // Raul is for a spell alone, so the creature uses that permission and the land has Kagha's.
    Scenario::new("A creature cast under Raul leaves Kagha's one play for a land")
        .interaction(&[NOTE, RAUL])
        .permanents(
            P0,
            &[
                Permanent::new(KAGHA).sick(),
                Permanent::new(RAUL).sick(),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[NOTE])
        .library(P0, &[FOREST, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.casts(THOPTER),
            ME.chooses(DecisionKind::ChooseObject, RAUL),
            Resolve,
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
        ]),
    // The second trip is from the hand, and the card is a new object there (see CR 400.7).
    with_kagha("Kagha leaves a milled card that was in a hand since and then discarded")
        .interaction(&[NOTE, RAISE, STUDY])
        .hand(P0, &[NOTE, RAISE, STUDY])
        .library(P0, &[THOPTER, SWAMP, ISLAND, MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            castable(Zone::Graveyard, THOPTER, true),
            ME.casts(RAISE),
            Resolve,
            ME.casts(STUDY),
            Resolve,
            ME.picks(THOPTER),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Graveyard, THOPTER, 1),
            castable(Zone::Graveyard, THOPTER, false),
        ]),
];

/// Elsha can't attack yet, so that no turn asks whether it does.
const ARRIVED: Permanent = Permanent::new(ELSHA).sick();
const LANDS_FOR_ELSHA: &[Permanent] =
    &[ARRIVED, Permanent::new(MOUNTAIN), Permanent::new(MOUNTAIN)];

const AS_THOUGH_IT_HAD_FLASH: &[Scenario] = &[
    Scenario::new("Elsha casts a sorcery from the top of the library in an opponent's upkeep")
        .interaction(&[HAMMER])
        .permanents(P0, LANDS_FOR_ELSHA)
        .library(P0, &[HAMMER, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(HAMMER),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.pt(ELSHA, 4, 4),
        ]),
    Scenario::new("Elsha gives no flash to a sorcery in hand and casts no creature from the top")
        .interaction(&[HAMMER, SHOCK])
        .permanents(P0, LANDS_FOR_ELSHA)
        .hand(P0, &[HAMMER, SHOCK])
        .library(P0, &[THOPTER, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            castable(Zone::Hand, HAMMER, true),
            castable(Zone::Library, THOPTER, false),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(Zone::Hand, HAMMER, false),
        ]),
    // Only Future Sight lets the creature be cast from there, and it says nothing of flash.
    Scenario::new("Elsha gives no flash to a creature that Future Sight lets you cast")
        .interaction(&[SIGHT, SHOCK])
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(SIGHT), Permanent::new(MOUNTAIN)],
        )
        .hand(P0, &[SHOCK])
        .library(P0, &[THOPTER, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            castable(Zone::Library, THOPTER, true),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(Zone::Library, THOPTER, false),
        ]),
    // Its own flash asks for a commander as its target, and Elsha's asks for nothing.
    Scenario::new("Elsha's flash lets Timely Ward enchant a creature that is no commander")
        .interaction(&[WARD])
        .permanents(
            P0,
            &[
                ARRIVED,
                Permanent::new(THOPTER).sick(),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .library(P0, &[WARD, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(WARD),
            ME.targets(THOPTER),
            Resolve,
            ME.controls(WARD, 1),
        ]),
    // The life is asked for by Bolas's Citadel, whose permission says nothing of flash. With one Mountain
    // the sorcery can't be paid for, and the instant in hand has the player asked.
    Scenario::new("Elsha gives no flash to a sorcery that Bolas's Citadel lets you cast for life")
        .interaction(&[CITADEL, HAMMER, SHOCK])
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(CITADEL), Permanent::new(MOUNTAIN)],
        )
        .hand(P0, &[SHOCK])
        .library(P0, &[HAMMER, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            castable(Zone::Library, HAMMER, true),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(Zone::Library, HAMMER, false),
        ]),
];

const DRAGONS: &[Scenario] = &[Scenario::new(
    "Korlessa casts a Dragon from the top of the library, and only at its own time",
)
.interaction(&[HATCHLING])
.battlefield(P0, &[KORLESSA, MOUNTAIN, MOUNTAIN])
.library(P0, &[HATCHLING, THOPTER, ISLAND])
.library(P1, &[ISLAND; 3])
.actions(&[
    castable(Zone::Library, HATCHLING, true),
    ME.casts(HATCHLING),
    castable(Zone::Library, THOPTER, false),
    Resolve,
    ME.controls(HATCHLING, 1),
    castable(Zone::Library, THOPTER, false),
])];

const UNDAUNTED: &[Scenario] = &[
    Scenario::new("Durnan's exiled creature costs {1} less with one opponent")
        .interaction(&[WURM])
        .battlefield(
            P0,
            &[DURNAN, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .library(P0, &[WURM, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(DURNAN),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, WURM, 1),
            ME.has_cards(Zone::Library, 3),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(WURM),
            ME.tapped(FOREST, 5),
            Resolve,
            ME.controls(WURM, 1),
        ]),
    Scenario::new("Durnan's exiled creature costs {2} less with two opponents")
        .seats(3)
        .interaction(&[WURM])
        .battlefield(P0, &[DURNAN, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[WURM, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(DURNAN),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(WURM),
            ME.tapped(FOREST, 4),
            Resolve,
            ME.controls(WURM, 1),
        ]),
    Scenario::new("Durnan's exiled creature may be cast on a later turn, even with Durnan gone")
        .interaction(&[WURM, HAMMER])
        .battlefield(P0, &[DURNAN, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[HAMMER])
        .library(P0, &[WURM, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.attacks_with(DURNAN),
            Resolve,
            ME.yes(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(HAMMER),
            THEM.targets(DURNAN),
            Resolve,
            ME.controls(DURNAN, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(WURM),
            ME.tapped(FOREST, 5),
            Resolve,
            ME.controls(WURM, 1),
        ]),
];

const FROM_EXILE: &[Scenario] = &[
    Scenario::new("Faldorn makes a Wolf for a land played from exile and none for one from hand")
        .battlefield(P0, &[FALDORN, MOUNTAIN])
        .hand(P0, &[SWAMP])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.activates(FALDORN, 1),
            Resolve,
            ME.plays(FOREST),
            stack(1),
            Resolve,
            ME.token_pt(WOLF, 2, 2),
            ME.controls(WOLF, 1),
        ]),
    Scenario::new("Faldorn makes one Wolf as a spell is cast from exile, not another as it enters")
        .battlefield(P0, &[FALDORN, MOUNTAIN])
        .hand(P0, &[SWAMP])
        .library(P0, &[THOPTER, ISLAND])
        .actions(&[
            ME.activates(FALDORN, 1),
            Resolve,
            ME.casts(THOPTER),
            stack(2),
            Resolve,
            ME.controls(WOLF, 1),
            Resolve,
            ME.controls(THOPTER, 1),
            stack(0),
            ME.controls(WOLF, 1),
        ]),
];

const ANY_NUMBER: &[Scenario] = &[Scenario::new(
    "Izzet Chemister casts both cards it exiled, a sorcery among them, for nothing",
)
.interaction(&[HAMMER, SHOCK])
.battlefield(P0, &[CHEMISTER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
.graveyard(P0, &[HAMMER, SHOCK])
.library(P0, &[ISLAND; 6])
.library(P1, &[ISLAND; 6])
.actions(&[
    ME.activates(CHEMISTER, 0),
    ME.targets(HAMMER),
    Resolve,
    ME.has(Zone::Exile, HAMMER, 1),
    advance_to(3, TurnStep::PrecombatMain),
    ME.activates(CHEMISTER, 0),
    Resolve,
    advance_to(5, TurnStep::PrecombatMain),
    ME.activates(CHEMISTER, 1),
    ME.controls(CHEMISTER, 0),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, HAMMER),
    ME.targets_player(THEM),
    ME.chooses(DecisionKind::CastOffer, SHOCK),
    ME.targets_player(THEM),
    stack(2),
    Resolve,
    Resolve,
    THEM.life(15),
])];

/// Mazzy can't attack yet, so that no turn asks whether it does.
const MAZZY_ARRIVED: Permanent = Permanent::new(MAZZY).sick();

const AURAS: &[Scenario] = &[
    Scenario::new("Mazzy exiles your Aura as it dies, and you cast it through your next turn")
        .interaction(&[STRENGTH, TRANQUILITY])
        .permanents(P0, &[MAZZY_ARRIVED, Permanent::new(PLAINS)])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[STRENGTH])
        .hand(P1, &[TRANQUILITY])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(STRENGTH),
            Resolve,
            ME.pt(MAZZY, 4, 6),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TRANQUILITY),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, STRENGTH, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(STRENGTH),
            Resolve,
            ME.pt(MAZZY, 4, 6),
        ]),
    Scenario::new("Mazzy improves another player's enchanted creature that attacks your opponent")
        .seats(3)
        .interaction(&[STRENGTH])
        .permanents(P0, &[MAZZY_ARRIVED])
        .battlefield(P1, &[BEARS, PLAINS])
        .hand(P1, &[STRENGTH])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STRENGTH),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            stack(1),
            Resolve,
            THEM.pt(BEARS, 5, 4),
        ]),
    Scenario::new("Mazzy leaves an enchanted creature that attacks you")
        .interaction(&[STRENGTH])
        .permanents(P0, &[MAZZY_ARRIVED])
        .battlefield(P1, &[BEARS, PLAINS])
        .hand(P1, &[STRENGTH])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STRENGTH),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            THEM.attacks_with(BEARS),
            stack(0),
            THEM.pt(BEARS, 3, 4),
        ]),
];

/// The Adventure of Tlincalli Hunter, Retrieve Prey.
const PREY: FaceIx = FaceIx::BACK;

const FREE_FROM_EXILE: &[Scenario] = &[
    Scenario::new("Tlincalli Hunter casts one creature spell from exile for {0} each turn")
        .interaction(&[WURM])
        .battlefield(
            P0,
            &[TLINCALLI, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[TLINCALLI, TLINCALLI])
        .graveyard(P0, &[WURM, BEARS])
        .actions(&[
            ME.casts_face(TLINCALLI, PREY),
            ME.targets(WURM),
            Resolve,
            ME.casts_face(TLINCALLI, PREY),
            Resolve,
            ME.tapped(FOREST, 4),
            Action::Cast {
                player: P0,
                card: WURM,
                face: FaceIx::FRONT,
                costs: Castings::NONE.with_keyed(3),
            },
            Resolve,
            ME.controls(WURM, 1),
            ME.tapped(FOREST, 4),
            // The second pays its mana cost.
            ME.casts(BEARS),
            ME.tapped(FOREST, 6),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Retrieve Prey's creature may be cast through the end of your next turn")
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[TLINCALLI])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            ME.casts_face(TLINCALLI, PREY),
            Resolve,
            ME.has(Zone::Exile, TLINCALLI, 1),
            advance_to(3, TurnStep::PrecombatMain),
            castable(Zone::Exile, BEARS, true),
            advance_to(5, TurnStep::PrecombatMain),
            castable(Zone::Exile, BEARS, false),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KAGHA, ONE_OF_THEM),
    (ELSHA, AS_THOUGH_IT_HAD_FLASH),
    (KORLESSA, DRAGONS),
    (DURNAN, UNDAUNTED),
    (FALDORN, FROM_EXILE),
    (CHEMISTER, ANY_NUMBER),
    (MAZZY, AURAS),
    (TLINCALLI, FREE_FROM_EXILE),
];
