//! What published rulings say of how a card meets another card, where no rules module's own
//! scenarios show it.

use vellum_card::{Castings, Colors, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const PROXY: &str = names::ARCANE_PROXY;
const ARCHETYPE: &str = names::ARCHETYPE_OF_COURAGE;
const ARCHIVIST: &str = names::ARCHIVIST_OF_OGHMA;
const CAVALIER: &str = names::ARGIVIAN_CAVALIER;
const OPPORTUNIST: &str = names::ARGOTHIAN_OPPORTUNIST;
const GUIDE: &str = names::ARMASAUR_GUIDE;
const POET: &str = names::ARROGANT_POET;
const ROIL: &str = names::INTO_THE_ROIL;
const RITES: &str = names::VILLAGE_RITES;
const EXTRACTION: &str = names::SURGICAL_EXTRACTION;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const POWERSTONE: &str = "Powerstone Token";

const PROTOTYPED: Action = Action::Cast {
    player: P0,
    card: PROXY,
    face: FaceIx::PROTOTYPE,
    costs: Castings::only(0),
};

/// A copy cast "without paying its mana cost" is cast for an alternative cost ([CR 118.9]), so
/// no overload cost can be paid, and a kicker or a mandatory additional cost still can or must.
/// A prototyped cast is judged by the prototype's characteristics ([CR 719.3a]), so Llawan
/// stops the blue one and not the colorless one.
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
/// [CR 719.3a]: https://yawgatog.com/resources/magic-rules/#R7193a
pub const PROXIES: &[Scenario] = &[
    Scenario::new("Arcane Proxy's free copy of Into the Roil may be kicked")
        .interaction(&[ROIL])
        .battlefield(P0, &[names::ISLAND; 5])
        .hand(P0, &[PROXY])
        .graveyard(P0, &[ROIL])
        .library(P0, &[names::PLAINS; 2])
        .battlefield(P1, &[FLIER])
        .actions(&[
            PROTOTYPED,
            Resolve,
            Resolve,
            ME.answers(
                DecisionKind::CastOffer,
                Pick::Cast {
                    card: ROIL,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
            ),
            ME.targets(FLIER),
            ME.tapped(names::ISLAND, 5),
            Resolve,
            THEM.has(Zone::Hand, FLIER, 1),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("Arcane Proxy's free copy of Village Rites still needs a sacrifice")
        .interaction(&[RITES])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND, VANILLA])
        .hand(P0, &[PROXY])
        .graveyard(P0, &[RITES])
        .library(P0, &[names::PLAINS; 3])
        .actions(&[
            PROTOTYPED,
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RITES),
            ME.picks(VANILLA),
            ME.has(Zone::Graveyard, VANILLA, 1),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
        ]),
    Scenario::new("Arcane Proxy's free copy of Damn can't be overloaded")
        .interaction(&[names::DAMN])
        .battlefield(P0, &[names::ISLAND; 3])
        .permanents(P0, &[Permanent::new(names::PLAINS); 4])
        .hand(P0, &[PROXY])
        .graveyard(P0, &[names::DAMN])
        .battlefield(P1, &[FLIER])
        .actions(&[
            PROTOTYPED,
            Resolve,
            Resolve,
            // Declining, and casting it on one target.
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, names::DAMN),
            ME.targets(FLIER),
            Resolve,
            THEM.has(Zone::Graveyard, FLIER, 1),
            ME.controls(PROXY, 1),
        ]),
    Scenario::new("Llawan stops a blue prototyped Proxy and not a colorless one")
        .interaction(&[names::LLAWAN_CEPHALID_EMPRESS])
        .battlefield(P0, &[names::ISLAND; 7])
        .hand(P0, &[PROXY])
        .battlefield(P1, &[names::LLAWAN_CEPHALID_EMPRESS])
        .actions(&[
            // Passing, and casting it for {7}.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(PROXY),
            ME.tapped(names::ISLAND, 7),
            Resolve,
            ME.pt(PROXY, 4, 3),
        ]),
];

/// Archetype of Courage reaches a creature that enters after it.
pub const LATER: &[Scenario] =
    &[
        Scenario::new("Archetype of Courage takes first strike from a creature that enters later")
            .interaction(&[names::YOUTHFUL_KNIGHT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ARCHETYPE])
            .library(P0, &[names::PLAINS; 2])
            .battlefield(P1, &[names::PLAINS; 2])
            .hand(P1, &[names::YOUTHFUL_KNIGHT])
            .library(P1, &[names::PLAINS; 2])
            .actions(&[
                THEM.casts(names::YOUTHFUL_KNIGHT),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ARCHETYPE),
                THEM.chooses(DecisionKind::Blocker, names::YOUTHFUL_KNIGHT),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, names::YOUTHFUL_KNIGHT, 1),
                ME.controls(ARCHETYPE, 1),
            ]),
    ];

/// "Whenever an opponent searches their library": the searcher must be an opponent and the
/// library their own.
pub const SEARCHES: &[Scenario] = &[
    Scenario::new("Archivist of Oghma ignores its controller searching an opponent's library")
        .interaction(&[EXTRACTION])
        .battlefield(P0, &[ARCHIVIST])
        .hand(P0, &[EXTRACTION])
        .library(P0, &[names::PLAINS; 2])
        .graveyard(P1, &[VANILLA])
        .actions(&[
            // Paid with 2 life.
            ME.casts(EXTRACTION),
            Resolve,
            ME.picks_up_to(VANILLA),
            THEM.has(Zone::Exile, VANILLA, 1),
            stack(0),
            ME.life(18),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Archivist of Oghma ignores an opponent searching its controller's library")
        .interaction(&[EXTRACTION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ARCHIVIST])
        .library(P0, &[names::PLAINS; 2])
        .graveyard(P0, &[VANILLA])
        // The land in hand keeps the turn at the main phase once the spell resolves.
        .hand(P1, &[EXTRACTION, names::ISLAND])
        .actions(&[
            // Paid with 2 life.
            THEM.casts(EXTRACTION),
            Resolve,
            THEM.picks_up_to(VANILLA),
            ME.has(Zone::Exile, VANILLA, 1),
            stack(0),
            ME.life(20),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Archivist of Oghma sees an opponent extract from their own library")
        .interaction(&[EXTRACTION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ARCHIVIST])
        .library(P0, &[names::PLAINS; 2])
        // The land in hand keeps the turn at the main phase once the spell resolves.
        .hand(P1, &[EXTRACTION, names::ISLAND])
        .graveyard(P1, &[VANILLA])
        .actions(&[
            // Paid with 2 life.
            THEM.casts(EXTRACTION),
            Resolve,
            THEM.picks_up_to(VANILLA),
            Resolve,
            ME.life(21),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
];

/// Enlist ([CR 702.154a]): "As this creature attacks, you may tap up to one untapped creature
/// you control that you didn't choose to attack with", and one creature pays for one enlist
/// ability.
///
/// [CR 702.154a]: https://yawgatog.com/resources/magic-rules/#R702154a
pub const ENLISTS: &[Scenario] = &[
    Scenario::new("One creature can't be enlisted by two attackers")
        .battlefield(P0, &[CAVALIER, CAVALIER, WATCHWOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAVALIER),
            ME.attacks_with(CAVALIER),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            ME.picks(WATCHWOLF),
            ME.tapped(WATCHWOLF, 1),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(13),
        ]),
    Scenario::new("An attacker enlists one creature though two could be tapped")
        .battlefield(P0, &[CAVALIER, WATCHWOLF, VANILLA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAVALIER),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            ME.picks(WATCHWOLF),
            ME.tapped(VANILLA, 0),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
];

/// A copy of a tapped permanent isn't tapped ([CR 707.2]): "Other effects (including
/// type-changing and text-changing effects), status, counters, and stickers are not copied."
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
pub const UNTAPPED_COPY: &[Scenario] =
    &[
        Scenario::new("A token copy of a tapped Powerstone token enters untapped")
            .interaction(&[names::RELMS_SKETCHING])
            .battlefield(P0, &[names::FOREST; 3])
            .permanents(P0, &[Permanent::new(names::ISLAND); 4])
            .hand(P0, &[OPPORTUNIST, names::RELMS_SKETCHING])
            .actions(&[
                ME.casts(OPPORTUNIST),
                ME.tapped(names::FOREST, 3),
                Resolve,
                Resolve,
                ME.tapped(POWERSTONE, 1),
                ME.casts(names::RELMS_SKETCHING),
                ME.targets(POWERSTONE),
                Resolve,
                ME.controls(POWERSTONE, 2),
                ME.tapped(POWERSTONE, 1),
            ]),
    ];

/// The three attackers matter only as the ability triggers.
pub const ATTACKERS_GONE: &[Scenario] =
    &[
        Scenario::new("Armasaur Guide's counter is still added after the Guide leaves combat")
            .battlefield(P0, &[GUIDE, VANILLA, WATCHWOLF])
            .battlefield(P1, &[names::ISLAND; 3])
            .hand(P1, &[props::REMOVAL.card])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(GUIDE),
                ME.attacks_with(VANILLA),
                ME.attacks_with(WATCHWOLF),
                ME.targets(WATCHWOLF),
                THEM.casts(props::REMOVAL.card),
                THEM.targets(GUIDE),
                ME.has(Zone::Hand, GUIDE, 1),
                ME.counters(WATCHWOLF, CounterKind::PlusOne, 1),
            ]),
    ];

/// Nobody gets priority between the payment and the flying: the opponent's first chance to act
/// is with a creature that Plummet can already target.
pub const PAID: &[Scenario] = &[Scenario::new(
    "Arrogant Poet already flies when an opponent can first respond to the payment",
)
.interaction(&[names::PLUMMET])
.battlefield(P0, &[POET])
.battlefield(P1, &[names::FOREST; 2])
.hand(P1, &[names::PLUMMET])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(POET),
    ME.yes(),
    ME.life(18),
    stack(0),
    THEM.casts(names::PLUMMET),
    ME.has(Zone::Graveyard, POET, 1),
])];

const LLAWAN: &str = names::LLAWAN_CEPHALID_EMPRESS;

/// Llawan returns an opponent's blue creature and leaves the rest, her own controller's too.
pub const BLUE: &[Scenario] = &[
    Scenario::new("Llawan returns only the opponent's blue creature")
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(P0, &[Permanent::new(VANILLA)])
        .hand(P0, &[LLAWAN])
        .battlefield(P1, &[VANILLA, FLIER])
        .actions(&[
            ME.casts(LLAWAN),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, VANILLA, 1),
            THEM.controls(FLIER, 1),
            ME.controls(VANILLA, 1),
            ME.colored(Zone::Battlefield, LLAWAN, Colors::BLUE),
        ]),
    Scenario::new("Llawan stops neither a blue sorcery nor a white creature spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LLAWAN])
        .battlefield(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P1, &[VANILLA, FLIER, props::UNTARGETED_SPELL.card])
        .actions(&[
            // Passing, the white creature and the blue sorcery, but not the blue creature.
            THEM.deciding(DecisionKind::Priority, 3),
            THEM.casts(FLIER),
            Resolve,
            THEM.controls(FLIER, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PROXY, PROXIES),
    (ARCHETYPE, LATER),
    (ARCHIVIST, SEARCHES),
    (CAVALIER, ENLISTS),
    (OPPORTUNIST, UNTAPPED_COPY),
    (GUIDE, ATTACKERS_GONE),
    (POET, PAID),
    (LLAWAN, BLUE),
];
