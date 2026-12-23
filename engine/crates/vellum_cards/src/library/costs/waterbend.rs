//! Waterbending ([CR 701.67](https://yawgatog.com/resources/magic-rules/#R70167)) for {X} of an
//! activation cost, instead of an exiled card's mana cost, and as a spell or ability resolves:
//! "unless you waterbend {2}" and "Ward—Waterbend {4}".

use crate::{names, props};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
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
