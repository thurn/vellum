//! What an effect does to one object for a while: abilities that can't be activated while their
//! permanent stays tapped ([CR 611.2b], [CR 602.5]), a card exiled from a hand until a permanent
//! leaves ([CR 610.3]), a token copy with a card type its original lacks ([CR 707.9b]), and a
//! permission to cast one spell from a graveyard ([CR 601.3]) that changes what the spell and its
//! permanent are ([CR 400.7a]).
//!
//! [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
//! [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
//! [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b

use vellum_card::{CounterKind, FaceIx, Subtype, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const NET: &str = names::BRAIDED_NET;
const BAT: &str = names::DEEP_CAVERN_BAT;
const SAHEELI: &str = names::SAHEELI_THE_SUNS_BRILLIANCE;
const JOURNAL: &str = names::TARRIANS_JOURNAL;
const TOMB: &str = "The Tomb of Aclazotz";
const BEARS: &str = props::GREEN_CREATURE.card;
const DRAGON: &str = names::SHIVAN_DRAGON;
const ALTAR: &str = names::ASHNODS_ALTAR;
const TRISKELION: &str = names::TRISKELION;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ESTATE: &str = names::VOLDAREN_ESTATE;
const INCUBATOR: &str = names::URZAS_INCUBATOR;
const LEYLINE: &str = names::LEYLINE_OF_TRANSFORMATION;
const LOXODON: &str = names::WOOLLY_LOXODON;
const MYCOSYNTH: &str = names::ENCROACHING_MYCOSYNTH;
const ENGINEER: &str = names::CHIEF_ENGINEER;

/// Braided Net with its three counters.
const NET_READY: Permanent = Permanent::new(NET).counters(CounterKind::Net, 3);
/// The back face of Tarrian's Journal.
const TOMB_READY: Permanent = Permanent::new(JOURNAL).transformed();

/// Whether `player` may cast `card` from `zone` now.
const fn may_cast(player: Player, card: &'static str, zone: Zone, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone,
        card,
        available,
    })
}

/// "Tap another target nonland permanent. Its activated abilities can't be activated for as long
/// as it remains tapped."
const LOCKED: &[Scenario] = &[
    Scenario::new("Braided Net stops a tapped permanent's abilities until it untaps")
        .interaction(&[DRAGON])
        .permanents(P0, &[NET_READY])
        .battlefield(P0, &[DRAGON, MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.can_activate(DRAGON, true),
            ME.activates(NET, 1),
            Resolve,
            ME.counters(NET, CounterKind::Net, 2),
            ME.tapped(DRAGON, 1),
            ME.can_activate(DRAGON, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.tapped(DRAGON, 0),
            ME.can_activate(DRAGON, true),
        ]),
    // "Braided Net's activated ability can target another nonland permanent that's already
    // tapped."
    Scenario::new("Braided Net locks a permanent that was already tapped")
        .interaction(&[DRAGON])
        .permanents(
            P0,
            &[
                NET_READY,
                Permanent::new(DRAGON).tapped(),
                Permanent::new(MOUNTAIN),
            ],
        )
        .actions(&[
            ME.can_activate(DRAGON, true),
            ME.activates(NET, 1),
            Resolve,
            ME.can_activate(DRAGON, false),
        ]),
    // Mana abilities are activated abilities too (see CR 605.1a).
    Scenario::new("Braided Net stops a mana ability")
        .interaction(&[ALTAR, names::VOLTAIC_KEY])
        .permanents(P0, &[NET_READY])
        .battlefield(P0, &[ALTAR, BEARS])
        .hand(P0, &[names::VOLTAIC_KEY])
        .actions(&[
            may_cast(ME, names::VOLTAIC_KEY, Zone::Hand, true),
            ME.activates(NET, 1),
            ME.targets(ALTAR),
            Resolve,
            may_cast(ME, names::VOLTAIC_KEY, Zone::Hand, false),
        ]),
    // The lock follows the target and binds whoever controls it, whatever becomes of its source.
    Scenario::new("an opponent's Braided Net locks a permanent even after it is destroyed")
        .interaction(&[names::SHATTER, DRAGON])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[DRAGON, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::SHATTER])
        .permanents(P1, &[NET_READY])
        .actions(&[
            ME.passes(),
            THEM.activates(NET, 1),
            Resolve,
            ME.can_activate(DRAGON, false),
            ME.casts(names::SHATTER),
            Resolve,
            THEM.controls(NET, 0),
            ME.tapped(DRAGON, 1),
            ME.can_activate(DRAGON, false),
        ]),
    // One that ended never starts again (see CR 611.2b): the second tap is not Braided Net's.
    Scenario::new("a lock that ended does not return as its permanent is tapped again")
        .interaction(&[names::ICY_MANIPULATOR, names::VOLTAIC_KEY, TRISKELION])
        .permanents(
            P0,
            &[
                NET_READY,
                Permanent::new(TRISKELION).counters(CounterKind::PlusOne, 3),
            ],
        )
        .battlefield(
            P0,
            &[names::ICY_MANIPULATOR, names::VOLTAIC_KEY, ISLAND, ISLAND],
        )
        .actions(&[
            ME.activates(NET, 1),
            ME.targets(TRISKELION),
            Resolve,
            ME.can_activate(TRISKELION, false),
            ME.activates(names::VOLTAIC_KEY, 0),
            ME.targets(TRISKELION),
            Resolve,
            ME.tapped(TRISKELION, 0),
            ME.can_activate(TRISKELION, true),
            ME.activates(names::ICY_MANIPULATOR, 0),
            ME.targets(TRISKELION),
            Resolve,
            ME.tapped(TRISKELION, 1),
            ME.can_activate(TRISKELION, true),
        ]),
];

/// "You may exile a nonland card from it until this creature leaves the battlefield."
const HELD: &[Scenario] = &[
    Scenario::new("Deep-Cavern Bat's card returns to its owner's hand as the Bat dies")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[BAT, names::LIGHTNING_BOLT])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(BAT),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Hand, BEARS, 0),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BAT),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Deep-Cavern Bat's controller may leave the hand alone")
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[BAT])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(BAT),
            Resolve,
            Resolve,
            ME.no(),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
    // See CR 610.3b: the event has already occurred, so "the object doesn't move".
    Scenario::new("Deep-Cavern Bat exiles nothing once it has left the battlefield")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[BAT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT, BEARS])
        .actions(&[
            ME.casts(BAT),
            Resolve,
            ME.passes(),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(BAT),
            Resolve,
            ME.controls(BAT, 0),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
    Scenario::new("each Deep-Cavern Bat returns only its own card")
        .interaction(&[names::LIGHTNING_BOLT, DRAGON])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[BAT, BAT, names::LIGHTNING_BOLT])
        .hand(P1, &[BEARS, DRAGON])
        .actions(&[
            ME.casts(BAT),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.casts(BAT),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, DRAGON, 1),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BAT),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Exile, 1),
        ]),
];

/// "Create a token that's a copy of another target creature or artifact you control, except it's an
/// artifact in addition to its other types. It gains haste."
const COPIED: &[Scenario] = &[
    // Shatter's "target artifact" finds the token, and the original is no artifact.
    Scenario::new("Saheeli's copy of a creature is an artifact")
        .interaction(&[names::SHATTER])
        .battlefield(P0, &[SAHEELI, BEARS, ISLAND, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[names::SHATTER])
        .actions(&[
            ME.activates(SAHEELI, 0),
            Resolve,
            ME.controls(BEARS, 2),
            ME.creature(BEARS, true),
            ME.passes(),
            THEM.casts(names::SHATTER),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Saheeli's copy attacks at once and is sacrificed at the end step")
        .battlefield(P0, &[SAHEELI, BEARS, ISLAND, MOUNTAIN])
        .actions(&[
            ME.activates(SAHEELI, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.attacking(BEARS, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // The type is one of the token's copiable values (see CR 707.9b). Terror's "nonartifact"
    // finds the original alone, Saheeli's copy goes at the end step, and Shatter finds the copy of it.
    Scenario::new("a copy of Saheeli's copy is an artifact")
        .interaction(&[names::TERROR, names::CACKLING_COUNTERPART, names::SHATTER])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                SAHEELI, BEARS, MOUNTAIN, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[names::TERROR, names::CACKLING_COUNTERPART])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[names::SHATTER])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(SAHEELI, 0),
            Resolve,
            ME.casts(names::TERROR),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(names::CACKLING_COUNTERPART),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::SHATTER),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Saheeli's copy of an artifact is that artifact")
        .interaction(&[ALTAR])
        .battlefield(P0, &[SAHEELI, ALTAR, ISLAND, MOUNTAIN])
        .actions(&[
            ME.activates(SAHEELI, 0),
            Resolve,
            ME.controls(ALTAR, 2),
            ME.creature(ALTAR, false),
        ]),
];

/// "You may cast a creature spell from your graveyard this turn. If you do, it enters with a
/// finality counter on it and is a Vampire in addition to its other types."
const CAST_ONCE: &[Scenario] = &[
    Scenario::new("The Tomb of Aclazotz's spell enters as a Vampire with a finality counter")
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEARS, BEARS])
        .actions(&[
            may_cast(ME, BEARS, Zone::Graveyard, false),
            ME.activates(TOMB, 1),
            Resolve,
            may_cast(ME, BEARS, Zone::Graveyard, true),
            ME.casts(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::Finality, 1),
            ME.has_subtype(BEARS, Subtype::Vampire, true),
            ME.has_subtype(BEARS, Subtype::Bear, true),
            // One permission, one spell.
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    // "Spend this mana only to cast a Vampire spell": the spell is one before it is cast, so
    // only Voldaren Estate's mana can pay for its {G}.
    Scenario::new("Voldaren Estate's mana pays for a Vampire spell of The Tomb of Aclazotz")
        .interaction(&[ESTATE])
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[ESTATE, MOUNTAIN])
        .graveyard(P0, &[BEARS])
        .actions(&[
            may_cast(ME, BEARS, Zone::Graveyard, false),
            ME.activates(TOMB, 1),
            Resolve,
            may_cast(ME, BEARS, Zone::Graveyard, true),
            ME.casts(BEARS),
            Resolve,
            ME.has_subtype(BEARS, Subtype::Vampire, true),
            ME.life(19),
        ]),
    Scenario::new("Urza's Incubator naming Vampire makes The Tomb of Aclazotz's spell cheaper")
        .interaction(&[INCUBATOR])
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[INCUBATOR])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(INCUBATOR),
            Resolve,
            ME.chooses_named("Vampire"),
            ME.activates(TOMB, 1),
            Resolve,
            // Only the reduction leaves one Forest enough.
            may_cast(ME, BEARS, Zone::Graveyard, true),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // "The same is true for creature spells you control and creature cards you own that aren't
    // on the battlefield."
    Scenario::new("Voldaren Estate's mana pays for a creature spell that is a Vampire everywhere")
        .interaction(&[ESTATE, LEYLINE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ESTATE, MOUNTAIN])
        .hand(P0, &[LEYLINE, BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(LEYLINE),
            Resolve,
            ME.chooses_named("Vampire"),
            advance_to(3, TurnStep::PrecombatMain),
            may_cast(ME, BEARS, Zone::Hand, true),
            ME.casts(BEARS),
            Resolve,
            ME.has_subtype(BEARS, Subtype::Vampire, true),
            ME.life(19),
        ]),
    // A face-down spell is a creature spell with no types of its own but those added to it.
    Scenario::new("a face-down spell that is a Vampire everywhere costs less to cast")
        .interaction(&[INCUBATOR, LEYLINE, LOXODON])
        // The Tomb is here so that the game has Vampire as a creature type to choose.
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[LEYLINE, INCUBATOR, LOXODON])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(LEYLINE),
            Resolve,
            ME.chooses_named("Vampire"),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(INCUBATOR),
            Resolve,
            ME.chooses_named("Vampire"),
            advance_to(5, TurnStep::PrecombatMain),
            ME.casts_face(LOXODON, FaceIx::DOWN),
            Resolve,
            ME.tapped(ISLAND, 1),
        ]),
    Scenario::new("The Tomb of Aclazotz's permission ends with the turn")
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            may_cast(ME, BEARS, Zone::Graveyard, true),
            advance_to(3, TurnStep::PrecombatMain),
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    Scenario::new("The Tomb of Aclazotz allows no artifact spell and no spell in combat")
        .interaction(&[ALTAR])
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEARS, ALTAR])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            may_cast(ME, ALTAR, Zone::Graveyard, false),
            may_cast(ME, BEARS, Zone::Graveyard, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    // "If you somehow activate the ability more than once during a turn, you can cast a creature
    // spell for each ability's permission."
    Scenario::new("two activations of The Tomb of Aclazotz allow two spells")
        .interaction(&[names::VOYAGING_SATYR])
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, names::VOYAGING_SATYR])
        .graveyard(P0, &[BEARS, BEARS, BEARS])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            ME.activates(names::VOYAGING_SATYR, 0),
            ME.targets(TOMB),
            Resolve,
            ME.activates(TOMB, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            may_cast(ME, BEARS, Zone::Graveyard, true),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    // "If another effect allows you to cast a creature spell from your graveyard, you may use that
    // permission and later use The Tomb of Aclazotz's ability to cast another creature spell."
    Scenario::new("a permanent's own permission is used before The Tomb of Aclazotz's")
        .interaction(&[names::KARADOR_GHOST_CHIEFTAIN])
        .permanents(P0, &[TOMB_READY])
        .battlefield(
            P0,
            &[
                names::KARADOR_GHOST_CHIEFTAIN,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .graveyard(P0, &[BEARS, BEARS, BEARS])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::Finality, 0),
            ME.has_subtype(BEARS, Subtype::Vampire, false),
            ME.casts(BEARS),
            Resolve,
            ME.has_subtype(BEARS, Subtype::Vampire, true),
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    Scenario::new("a countered spell uses up The Tomb of Aclazotz's permission")
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[ISLAND])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            ME.casts(BEARS),
            THEM.casts(names::COUNTERSPELL),
            ME.has(Zone::Graveyard, BEARS, 1),
            may_cast(ME, BEARS, Zone::Graveyard, false),
        ]),
    // "The creature spell you cast will be a Vampire in addition to its other types while on the
    // stack", so an ability that triggers on a Vampire spell copies it. The copy was not cast: its
    // token is no Vampire and has no counter.
    Scenario::new("The Tomb of Aclazotz's spell is a Vampire on the stack and its copy is not")
        .interaction(&[names::REFLECTIONS_OF_LITTJARA])
        .permanents(P0, &[TOMB_READY])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST],
        )
        .hand(P0, &[names::REFLECTIONS_OF_LITTJARA])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(names::REFLECTIONS_OF_LITTJARA),
            Resolve,
            ME.chooses_named("Vampire"),
            ME.activates(TOMB, 1),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.has_subtype(BEARS, Subtype::Vampire, false),
            ME.counters(BEARS, CounterKind::Finality, 0),
            Resolve,
            ME.controls(BEARS, 2),
            ME.has_subtype(BEARS, Subtype::Vampire, true),
        ]),
    // "It" is exiled as it would die, and a new object from there is no Vampire.
    Scenario::new("The Tomb of Aclazotz's creature is exiled as it would die")
        .interaction(&[names::LIGHTNING_BOLT])
        .permanents(P0, &[TOMB_READY])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(TOMB, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
];

/// "The same is true for permanent spells you control and nonland permanent cards you own that
/// aren't on the battlefield."
const SPELLS_CHANGED: &[Scenario] = &[
    // "Artifact spells you cast have convoke": the Bears spell is an artifact one, so Chief
    // Engineer can pay its {1} and one Forest is enough.
    Scenario::new("a creature spell made an artifact has Chief Engineer's convoke")
        .interaction(&[ENGINEER])
        .battlefield(P0, &[MYCOSYNTH, ENGINEER, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            may_cast(ME, BEARS, Zone::Hand, true),
            ME.casts(BEARS),
            ME.tapped(ENGINEER, 1),
            ME.tapped(FOREST, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NET, LOCKED),
    (BAT, HELD),
    (SAHEELI, COPIED),
    (JOURNAL, CAST_ONCE),
    (MYCOSYNTH, SPELLS_CHANGED),
];
