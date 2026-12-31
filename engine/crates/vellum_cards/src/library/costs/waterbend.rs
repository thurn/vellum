//! Waterbending ([CR 701.67](https://yawgatog.com/resources/magic-rules/#R70167)) for {X} of an
//! activation cost, as a spell's additional cost, instead of an exiled card's mana cost, and as a
//! spell or ability resolves: "unless you waterbend {2}" and "Ward—Waterbend {4}".

use crate::{names, props};
use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

const KATARA: &str = names::KATARA_WATER_TRIBES_HOPE;
const HAMA: &str = names::HAMA_THE_BLOODBENDER;
const LESSON: &str = names::WATERBENDING_LESSON;
const UNAGI: &str = names::THE_UNAGI_OF_KYOSHI_ISLAND;
const ARTIFACT: &str = props::ARTIFACT.card;
const CREATURE: &str = props::VANILLA.card;
const REMOVAL: &str = props::REMOVAL.card;
const DRAW_TWO: &str = names::DIVINATION;
const TAXER: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const SPIRIT: &str = names::BENEVOLENT_RIVER_SPIRIT;
const VISIONS: &str = names::FOGGY_SWAMP_VISIONS;
const RUIN: &str = names::RUINOUS_WATERBENDING;
const REVIVAL: &str = names::SPIRIT_WATER_REVIVAL;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const AANG: &str = names::AANG_SWIFT_SAVIOR;
const OCEANS_FURY: &str = "Aang and La, Ocean's Fury";
const FLIER: &str = props::FLIER.card;

/// "Waterbend {X}: ... X can't be 0." ([CR 701.67a]): "“Waterbend [cost]” means “Pay [cost].
/// For each generic mana in that cost, you may tap an untapped artifact or creature you control
/// rather than pay that mana.”" The X announced is the generic mana of that cost.
///
/// [CR 701.67a]: https://yawgatog.com/resources/magic-rules/#R70167a
pub const WATERBEND_X: &[Scenario] = &[
    // Katara, the Sambar that came this turn, the artifact and the Island pay up to 4, and 0 is
    // not offered.
    Scenario::new("Waterbending {X} taps creatures, one of them summoning sick, and an artifact")
        .permanents(
            P0,
            &[
                Permanent::new(KATARA),
                Permanent::new(CREATURE).sick(),
                Permanent::new(ARTIFACT),
                Permanent::new(names::ISLAND),
            ],
        )
        .actions(&[
            ME.activates(KATARA, 1),
            ME.deciding(DecisionKind::X, 4),
            ME.x(4),
            // The artifact is then the one way left to pay beside the Island.
            ME.chooses(DecisionKind::ManaPayment, KATARA),
            ME.chooses(DecisionKind::ManaPayment, CREATURE),
            ME.tapped(KATARA, 1),
            ME.tapped(CREATURE, 1),
            ME.tapped(ARTIFACT, 1),
            ME.tapped(names::ISLAND, 1),
            Resolve,
            ME.pt(KATARA, 4, 4),
            ME.pt(CREATURE, 4, 4),
        ]),
    Scenario::new("Waterbending {X} pays no more than the X announced by tapping")
        .battlefield(P0, &[KATARA, CREATURE, names::ISLAND])
        .actions(&[
            ME.activates(KATARA, 1),
            ME.x(1),
            ME.chooses(DecisionKind::ManaPayment, CREATURE),
            ME.tapped(CREATURE, 1),
            ME.tapped(KATARA, 0),
            ME.tapped(names::ISLAND, 0),
            Resolve,
            ME.pt(KATARA, 1, 1),
        ]),
    Scenario::new("An ability whose X can't be 0 needs something to pay 1 with")
        .permanents(P0, &[Permanent::new(KATARA).tapped()])
        .hand(P0, &[names::ISLAND])
        .actions(&[ME.can_activate(KATARA, false)]),
];

/// The exiled card's alternative cost ([CR 118.9]): "Some spells have alternative costs. An
/// alternative cost is a cost listed in a spell's text, or applied to it from another effect,
/// that its controller may pay rather than paying the spell's mana cost."
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
pub const WATERBEND_INSTEAD: &[Scenario] = &[
    Scenario::new("The exiled card is cast by tapping permanents for its mana value")
        .interaction(&[DRAW_TWO])
        .battlefield(P0, &[names::SWAMP; 5])
        .permanents(P0, &[Permanent::new(CREATURE), Permanent::new(ARTIFACT)])
        .hand(P0, &[HAMA])
        .library(P0, &[names::ISLAND; 3])
        .graveyard(P0, &[ARTIFACT])
        .graveyard(P1, &[DRAW_TWO])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(HAMA),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, DRAW_TWO, 1),
            THEM.has(Zone::Graveyard, names::PLAINS, 3),
            // Hama, the Sambar and the artifact pay {3}: the lands are tapped, and Hama came
            // this turn.
            ME.casts(DRAW_TWO),
            ME.chooses(DecisionKind::ManaPayment, HAMA),
            ME.chooses(DecisionKind::ManaPayment, CREATURE),
            ME.tapped(HAMA, 1),
            ME.tapped(CREATURE, 1),
            ME.tapped(ARTIFACT, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    // [CR 701.67b](https://yawgatog.com/resources/magic-rules/#R70167b): "the alternate method
    // to pay for mana described in rule 701.67a may be used only to pay for the amount of
    // generic mana in the waterbend cost". Thalia's tax of {1} is paid by the sixth Swamp.
    Scenario::new("Tapping permanents doesn't pay a tax on the exiled card")
        .interaction(&[DRAW_TWO, TAXER])
        .battlefield(P0, &[names::SWAMP; 6])
        .permanents(
            P0,
            &[
                Permanent::new(CREATURE),
                Permanent::new(TAXER),
                Permanent::new(ARTIFACT),
            ],
        )
        .hand(P0, &[HAMA])
        .library(P0, &[names::ISLAND; 3])
        .graveyard(P1, &[DRAW_TWO])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(HAMA),
            Resolve,
            Resolve,
            ME.yes(),
            ME.tapped(names::SWAMP, 5),
            ME.casts(DRAW_TWO),
            ME.chooses(DecisionKind::ManaPayment, HAMA),
            ME.chooses(DecisionKind::ManaPayment, CREATURE),
            ME.chooses(DecisionKind::ManaPayment, TAXER),
            ME.tapped(ARTIFACT, 0),
            ME.tapped(names::SWAMP, 6),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    // The opponent's creature spell gives priority on their turn, with Counterspell in hand to
    // cast and not the exiled Death Ward.
    Scenario::new("The exiled card is castable only during its caster's own turn")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[HAMA, props::INSTANT.card])
        .library(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[CREATURE])
        .graveyard(P1, &[props::REGENERATION.card])
        .library(P1, &[names::PLAINS; 5])
        .actions(&[
            ME.casts(HAMA),
            Resolve,
            Resolve,
            ME.yes(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CREATURE),
            ME.deciding(DecisionKind::Priority, 2),
            ME.passes(),
            // On their next turn the permission still stands, and Hama pays the {1}.
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(props::REGENERATION.card),
            ME.targets(HAMA),
            ME.chooses(DecisionKind::ManaPayment, HAMA),
            ME.tapped(HAMA, 1),
        ]),
    // [CR 611.2b](https://yawgatog.com/resources/magic-rules/#R6112b): the permission lasts "for
    // as long as" its player controls Hama, and Oust puts Hama into the library. The land in hand
    // keeps priority, with the exiled card not among the choices.
    Scenario::new("The exiled card can't be cast once Hama is gone")
        .interaction(&[DRAW_TWO])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::PLAINS,
                ARTIFACT,
                CREATURE,
                CREATURE,
            ],
        )
        .hand(P0, &[HAMA, props::SORCERY.card, names::ISLAND])
        .library(P0, &[names::ISLAND; 3])
        .graveyard(P1, &[DRAW_TWO])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(HAMA),
            Resolve,
            Resolve,
            ME.yes(),
            ME.casts(props::SORCERY.card),
            ME.targets(HAMA),
            Resolve,
            ME.controls(HAMA, 0),
            THEM.has(Zone::Exile, DRAW_TWO, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// The cost of an "unless" paid as the spell resolves ([CR 118.12a]): "This means the same thing
/// as “[A player may do something else]. If [that player doesn’t], [do something].”"
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
pub const UNLESS_WATERBEND: &[Scenario] = &[
    Scenario::new("Tapping a creature and an artifact as the spell resolves keeps the card")
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(P0, &[Permanent::new(CREATURE), Permanent::new(ARTIFACT)])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ManaPayment, CREATURE),
            ME.tapped(CREATURE, 1),
            ME.tapped(ARTIFACT, 1),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Declining to waterbend discards a card")
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(P0, &[Permanent::new(CREATURE), Permanent::new(ARTIFACT)])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.no(),
            ME.tapped(CREATURE, 0),
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
        ]),
    Scenario::new("One creature can't waterbend {2}, so the card is discarded")
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(P0, &[Permanent::new(CREATURE)])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.tapped(CREATURE, 0),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// Ward's cost ([CR 702.21a]): "Whenever this permanent becomes the target of a spell or ability
/// an opponent controls, counter that spell or ability unless that player pays [cost]." That
/// player taps their own permanents.
///
/// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
pub const WARD_WATERBEND: &[Scenario] = &[
    Scenario::new("The spell's controller waterbends for ward with their own permanents")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNAGI])
        .battlefield(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                CREATURE,
                CREATURE,
                ARTIFACT,
            ],
        )
        .hand(P1, &[REMOVAL])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.chooses(DecisionKind::ManaPayment, CREATURE),
            THEM.chooses(DecisionKind::ManaPayment, CREATURE),
            THEM.tapped(CREATURE, 2),
            THEM.tapped(ARTIFACT, 1),
            THEM.tapped(names::ISLAND, 4),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, UNAGI, 1),
        ]),
    Scenario::new("Ward counters the spell of a player who can't waterbend {4}")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNAGI])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND, CREATURE])
        .hand(P1, &[REMOVAL])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, REMOVAL, 1),
            THEM.tapped(CREATURE, 0),
            ME.controls(UNAGI, 1),
        ]),
];

/// P0 casts `card` and chooses to pay its additional cost.
const fn waterbending(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// A waterbend cost of a spell is part of what the spell costs, and only its generic mana can
/// be paid with artifacts and creatures ([CR 701.67a]): "For each generic mana in that cost,
/// you may tap an untapped artifact or creature you control rather than pay that mana."
/// Benevolent River Spirit costs {U}{U} and waterbend {5}.
///
/// [CR 701.67a]: https://yawgatog.com/resources/magic-rules/#R70167a
pub const FIXED: &[Scenario] = &[
    // A creature that came under its controller's control this turn taps too: no ability of
    // its own taps it (see CR 302.6).
    Scenario::new("three Islands and four creatures cast a spell with waterbend {5}")
        .permanents(
            P0,
            &[
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(THOPTER),
                Permanent::new(THOPTER),
                Permanent::new(THOPTER),
                Permanent::new(BEARS).sick(),
            ],
        )
        .hand(P0, &[SPIRIT])
        .library(P0, &[names::FOREST])
        .actions(&[
            ME.casts(SPIRIT),
            // The three Ornithopters are then the only way to pay the rest.
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.tapped(names::ISLAND, 3),
            ME.tapped(THOPTER, 3),
            ME.tapped(BEARS, 1),
            Resolve,
            ME.controls(SPIRIT, 1),
            // The Spirit's scry leaves the only card of the library where it is.
            Resolve,
            ME.done_picking(),
        ]),
    // Six Ornithopters for a cost of five: the Islands pay the two blue symbols, and one
    // Ornithopter stays untapped.
    Scenario::new("creatures pay no more than the waterbend cost")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .hand(P0, &[SPIRIT])
        .library(P0, &[names::FOREST])
        .actions(&[
            ME.casts(SPIRIT),
            ME.tapped(names::ISLAND, 2),
            ME.tapped(THOPTER, 5),
            Resolve,
            ME.controls(SPIRIT, 1),
            // The Spirit's scry leaves the only card of the library where it is.
            Resolve,
            ME.done_picking(),
        ]),
];

/// Aang, Swift Savior's "Waterbend {8}: Transform Aang" when something else changes its cost or
/// what may pay for it. A creature tapped for waterbend pays for one generic mana of the
/// waterbend cost, whatever the total became
/// ([CR 701.67b](https://yawgatog.com/resources/magic-rules/#R70167b)).
pub const ACTIVATED: &[Scenario] = &[
    Scenario::new("Aang and a creature that entered this turn tap for his waterbend cost")
        .permanents(
            P0,
            &[
                Permanent::new(AANG).sick(),
                Permanent::new(BEARS).sick(),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .actions(&[
            ME.activates(AANG, 1),
            ME.chooses(DecisionKind::ManaPayment, AANG),
            ME.tapped(BEARS, 1),
            ME.tapped(names::ISLAND, 6),
            Resolve,
            ME.controls(OCEANS_FURY, 1),
            ME.tapped(OCEANS_FURY, 1),
        ]),
    // Aang, four Islands and Sol Ring's two mana pay seven. The Ring can't also be tapped for
    // the eighth.
    Scenario::new("Sol Ring can't make mana and be tapped for the same waterbend cost")
        .interaction(&[names::SOL_RING])
        .battlefield(
            P0,
            &[
                AANG,
                names::SOL_RING,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::ISLAND])
        .actions(&[
            ME.can_activate(AANG, false),
            ME.plays(names::ISLAND),
            ME.can_activate(AANG, true),
        ]),
    // The cost is {10}, of which creatures pay eight.
    Scenario::new("creatures can't pay what Suppression Field adds to a waterbend cost")
        .interaction(&[names::SUPPRESSION_FIELD])
        .battlefield(
            P0,
            &[
                AANG,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::ISLAND])
        .battlefield(P1, &[names::SUPPRESSION_FIELD])
        .actions(&[
            ME.can_activate(AANG, false),
            ME.plays(names::ISLAND),
            ME.activates(AANG, 1),
            ME.chooses(DecisionKind::ManaPayment, AANG),
            ME.tapped(names::ISLAND, 2),
            ME.tapped(THOPTER, 7),
            Resolve,
            ME.controls(OCEANS_FURY, 1),
        ]),
    // The cost is {6}, all of which creatures may pay.
    Scenario::new("six creatures pay a waterbend cost that Training Grounds reduced")
        .interaction(&[names::TRAINING_GROUNDS])
        .battlefield(
            P0,
            &[
                AANG,
                names::TRAINING_GROUNDS,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .actions(&[
            ME.activates(AANG, 1),
            ME.chooses(DecisionKind::ManaPayment, AANG),
            ME.tapped(THOPTER, 5),
            Resolve,
            ME.controls(OCEANS_FURY, 1),
        ]),
];

/// The X of "waterbend {X}" is chosen before the targets it counts (see CR 601.2b and CR
/// 601.2c). With X 2, Foggy Swamp Visions exiles two creature cards from two graveyards,
/// copies each, and sacrifices both tokens at its controller's next end step.
pub const X: &[Scenario] = &[
    Scenario::new("waterbend {X} for 2 exiles and copies two creature cards")
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, THOPTER, THOPTER],
        )
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[FLIER])
        .hand(P0, &[VISIONS])
        .actions(&[
            ME.casts(VISIONS),
            ME.x(2),
            // The other creature card is the second target without a question.
            ME.targets(BEARS),
            ME.tapped(names::SWAMP, 3),
            ME.tapped(THOPTER, 2),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, FLIER, 1),
            ME.controls(BEARS, 1),
            ME.controls(FLIER, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 0),
            ME.controls(FLIER, 0),
        ]),
    Scenario::new("waterbend {X} for 0 costs nothing and exiles nothing")
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP, THOPTER])
        .graveyard(P0, &[BEARS])
        .hand(P0, &[VISIONS])
        .actions(&[
            ME.casts(VISIONS),
            ME.x(0),
            ME.tapped(THOPTER, 0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
];

/// "As an additional cost to cast this spell, you may waterbend {4}." Ruinous Waterbending
/// gives every creature -2/-2, and its caster gains 1 life for each creature that dies this
/// turn only if they paid.
pub const OPTIONAL: &[Scenario] = &[
    Scenario::new("a spell whose optional waterbend cost was paid does more")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .battlefield(P1, &[WOLF])
        .hand(P0, &[RUIN])
        .actions(&[
            waterbending(RUIN),
            ME.tapped(names::SWAMP, 3),
            ME.tapped(THOPTER, 4),
            Resolve,
            ME.controls(THOPTER, 0),
            THEM.controls(WOLF, 1),
            // Four Ornithopters died.
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.life(24),
        ]),
    Scenario::new("a spell whose optional waterbend cost was not paid taps no creature")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .battlefield(P1, &[WOLF])
        .hand(P0, &[RUIN])
        .actions(&[
            ME.casts(RUIN),
            ME.tapped(names::SWAMP, 3),
            ME.tapped(THOPTER, 0),
            Resolve,
            ME.controls(THOPTER, 0),
            THEM.controls(WOLF, 1),
            ME.life(20),
        ]),
];

/// Spirit Water Revival with waterbend {6} paid: seven cards, the graveyard gone, and nine
/// cards kept through the cleanup step.
pub const REPLACED: &[Scenario] = &[
    Scenario::new("a paid waterbend cost replaces two cards with seven and lifts the hand limit")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .hand(P0, &[REVIVAL, names::FOREST, names::FOREST])
        .graveyard(P0, &[names::ISLAND, names::ISLAND])
        .library(P0, &[names::ISLAND; 8])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            waterbending(REVIVAL),
            ME.tapped(THOPTER, 6),
            Resolve,
            ME.has_cards(Zone::Hand, 9),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Library, 3),
            ME.has(Zone::Exile, REVIVAL, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.has_cards(Zone::Hand, 9),
        ]),
    Scenario::new("without the waterbend cost two cards are drawn")
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND, THOPTER])
        .hand(P0, &[REVIVAL])
        .graveyard(P0, &[names::ISLAND])
        .library(P0, &[names::ISLAND; 8])
        .actions(&[
            ME.casts(REVIVAL),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 1),
            ME.has(Zone::Exile, REVIVAL, 1),
        ]),
];
