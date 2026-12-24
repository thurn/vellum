//! Rooms ([CR 709.5]): the door a Room enters with, the special action that unlocks a locked
//! one, the abilities that trigger on it, and what a copy of a Room has. Grand Entryway // Elegant
//! Rotunda has a "when you unlock this door" on each half, and Optimistic Scavenger has Eerie.
//!
//! [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095

use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const ENTRYWAY: &str = names::GRAND_ENTRYWAY;
const ROTUNDA: &str = names::ELEGANT_ROTUNDA;
const SCAVENGER: &str = names::OPTIMISTIC_SCAVENGER;
const GLIMMER: &str = "Glimmer Token";
const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: Permanent = Permanent::new(names::PLAINS);

/// "These abilities trigger when that permanent is given the appropriate unlocked designation,
/// regardless of whether it was given that designation while entering the battlefield or after
/// entering the battlefield." ([CR 709.5h]) The ability of the half cast triggers as the Room
/// enters. Unlocking the other door is a special action, which uses no stack, and only that
/// door's ability triggers then.
///
/// [CR 709.5h]: https://yawgatog.com/resources/magic-rules/#R7095h
pub const UNLOCKS: &[Scenario] = &[
    Scenario::new("the half of a Room that was cast is unlocked as it enters, and the other later")
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(BEARS),
            ],
        )
        .hand(P0, &[ROOM])
        .actions(&[
            ME.casts(ROOM),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(GLIMMER, 1),
            ME.tapped(names::PLAINS, 2),
            ME.unlocks(ROOM, ROTUNDA),
            ME.tapped(names::PLAINS, 5),
            ME.target_count(1),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.controls(GLIMMER, 1),
        ]),
    Scenario::new("the right half of a Room is cast, and its left door unlocked")
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(BEARS),
            ],
        )
        .hand(P0, &[ROOM])
        .actions(&[
            ME.casts_face(ROOM, FaceIx::BACK),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.controls(GLIMMER, 0),
            ME.unlocks(ROOM, ENTRYWAY),
            Resolve,
            ME.controls(GLIMMER, 1),
            ME.pt(BEARS, 3, 3),
        ]),
];

/// "Such an ability triggers when that permanent has one of the two unlocked designations and
/// gets the other" ([CR 709.5i]). Eerie triggers as a Room enters, which is an enchantment, and
/// again as its second door is unlocked, but not as the first of two locked doors is.
///
/// [CR 709.5i]: https://yawgatog.com/resources/magic-rules/#R7095i
pub const FULLY_UNLOCKS: &[Scenario] = &[
    Scenario::new("Eerie triggers as a Room enters and as it is fully unlocked")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(SCAVENGER),
            ],
        )
        .hand(P0, &[ROOM])
        .actions(&[
            ME.casts_face(ROOM, FaceIx::BACK),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, SCAVENGER),
            ME.target_count(0),
            stack(2),
            Resolve,
            Resolve,
            ME.pt(SCAVENGER, 2, 2),
            ME.unlocks(ROOM, ENTRYWAY),
            ME.chooses(DecisionKind::TriggerOrder, SCAVENGER),
            stack(2),
            Resolve,
            // The Glimmer that the door creates is an enchantment that enters.
            ME.targets(SCAVENGER),
            Resolve,
            Resolve,
            ME.pt(SCAVENGER, 4, 4),
        ]),
    Scenario::new("unlocking the first of a Room's two locked doors does not fully unlock it")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(SCAVENGER),
                Permanent::new(ROOM).doors(false, false),
            ],
        )
        .actions(&[
            ME.unlocks(ROOM, ROTUNDA),
            ME.target_count(0),
            stack(1),
            Resolve,
            ME.pt(SCAVENGER, 1, 1),
        ]),
    Scenario::new("Eerie does not trigger as an opponent fully unlocks a Room")
        .interaction(&[ROOM])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SCAVENGER)])
        .permanents(
            P1,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .actions(&[
            THEM.unlocks(ROOM, ROTUNDA),
            THEM.target_count(0),
            stack(1),
            Resolve,
            ME.pt(SCAVENGER, 1, 1),
        ]),
];

/// "If it’s entering the battlefield and neither half was cast as a spell, it enters with neither
/// unlocked designation." ([CR 709.5d]) A Room that leaves and returns has both doors locked, no
/// ability of its triggers, and either door can be unlocked again.
///
/// [CR 709.5d]: https://yawgatog.com/resources/magic-rules/#R7095d
pub const RETURNED: &[Scenario] =
    &[
        Scenario::new("a Room put onto the battlefield has both doors locked")
            .interaction(&[names::FLICKER])
            .permanents(
                P0,
                &[
                    Permanent::new(names::ISLAND),
                    Permanent::new(names::ISLAND),
                    PLAINS,
                    PLAINS,
                    Permanent::new(ROOM).doors(true, true),
                ],
            )
            .hand(P0, &[names::FLICKER])
            .actions(&[
                ME.casts(names::FLICKER),
                ME.targets(ROOM),
                Resolve,
                stack(0),
                ME.controls(ROOM, 1),
                ME.controls(GLIMMER, 0),
                ME.unlocks(ROOM, ENTRYWAY),
                Resolve,
                ME.controls(GLIMMER, 1),
            ]),
    ];

/// "“Left half unlocked” and “right half unlocked” are designations that a permanent on the
/// battlefield can have" ([CR 709.5c]), and a copy does not have those of what it copies: only
/// "the existence of each half" is copied ([CR 709.5b]). An artifact that becomes a copy of a
/// fully unlocked Room has both doors locked, and its controller can unlock one of them.
///
/// [CR 709.5b]: https://yawgatog.com/resources/magic-rules/#R7095b
/// [CR 709.5c]: https://yawgatog.com/resources/magic-rules/#R7095c
pub const COPIED: &[Scenario] =
    &[
        Scenario::new("a permanent that becomes a copy of a Room has both doors locked")
            .interaction(&[names::MIRAGE_MIRROR])
            .permanents(
                P0,
                &[
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    Permanent::new(names::MIRAGE_MIRROR),
                ],
            )
            .permanents(P1, &[Permanent::new(ROOM).doors(true, true)])
            .actions(&[
                ME.activates(names::MIRAGE_MIRROR, 0),
                ME.targets(ROOM),
                Resolve,
                stack(0),
                ME.controls(ROOM, 1),
                ME.unlocks(ROOM, ENTRYWAY),
                Resolve,
                ME.controls(GLIMMER, 1),
                THEM.controls(GLIMMER, 0),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(names::MIRAGE_MIRROR, 1),
            ]),
    ];

/// "A player who controls a permanent that has one or more locked halves may pay the mana cost of
/// a locked half of that permanent" ([CR 709.5e]), whoever owns it, and "any time they have
/// priority and the stack is empty during a main phase of their turn", so not in response to a
/// spell nor on another player's turn.
///
/// [CR 709.5e]: https://yawgatog.com/resources/magic-rules/#R7095e
pub const WHO_AND_WHEN: &[Scenario] = &[
    Scenario::new("a Room is unlocked by its controller, who does not own it")
        .interaction(&[names::AVARICE_TOTEM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(names::AVARICE_TOTEM),
            ],
        )
        .permanents(P1, &[Permanent::new(ROOM).doors(false, false)])
        .actions(&[
            ME.activates(names::AVARICE_TOTEM, 0),
            ME.targets(ROOM),
            Resolve,
            ME.controls(ROOM, 1),
            ME.unlocks(ROOM, ENTRYWAY),
            Resolve,
            ME.controls(GLIMMER, 1),
            THEM.controls(GLIMMER, 0),
        ]),
    Scenario::new("a door is not unlocked in response to a spell")
        .interaction(&[SCAVENGER])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .hand(P0, &[SCAVENGER])
        .actions(&[
            // Pass, cast the Scavenger and unlock the right door.
            ME.deciding(DecisionKind::Priority, 3),
            ME.casts(SCAVENGER),
            // Passing is all there is to do.
            ME.deciding(DecisionKind::Priority, 1),
            Resolve,
            ME.deciding(DecisionKind::Priority, 2),
            ME.has(Zone::Hand, SCAVENGER, 0),
        ]),
];

/// "In every zone except the stack, the characteristics of a split card are those of its two
/// halves combined" ([CR 709.4]), but a permission to cast a spell asks about the half being cast.
/// Lurrus lets its controller cast a permanent spell with mana value 2 or less from their
/// graveyard: Grand Entryway is one, though the card has mana value 5, and Elegant Rotunda is not.
/// Meddling Mage forbids the spells with one name, so naming Elegant Rotunda leaves the other half.
///
/// [CR 709.4]: https://yawgatog.com/resources/magic-rules/#R7094
pub const BY_HALF: &[Scenario] = &[
    Scenario::new("a half of a Room is cast from a graveyard by its own mana value")
        .interaction(&[names::LURRUS_OF_THE_DREAM_DEN])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(names::LURRUS_OF_THE_DREAM_DEN),
            ],
        )
        .graveyard(P0, &[ROOM])
        .actions(&[
            // Pass, and cast Grand Entryway.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(ROOM),
            Resolve,
            Resolve,
            ME.controls(ROOM, 1),
            ME.controls(GLIMMER, 1),
            ME.has(Zone::Graveyard, ROOM, 0),
        ]),
    Scenario::new("a half of a Room is named, and the other half can still be cast")
        .interaction(&[names::MEDDLING_MAGE])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[ROOM, names::MEDDLING_MAGE])
        .actions(&[
            ME.casts(names::MEDDLING_MAGE),
            Resolve,
            ME.names(ROTUNDA),
            // Pass, and cast Grand Entryway.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(ROOM),
            Resolve,
            Resolve,
            ME.controls(GLIMMER, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ROOM, UNLOCKS),
    (SCAVENGER, FULLY_UNLOCKS),
    (ROOM, RETURNED),
    (ROOM, COPIED),
    (ROOM, WHO_AND_WHEN),
    (ROOM, BY_HALF),
];
