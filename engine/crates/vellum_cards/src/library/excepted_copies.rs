//! Copies made with an exception that sets a number or is an effect of its own ([CR 707.9]):
//! "Copy effects may include modifications or exceptions to the copying process." Casualty X's
//! copy with its starting loyalty and a permanent that enters as a copy with a counter. Then what a
//! card asks of a spell that wasn't cast and of a permanent dealt noncombat damage. Last, a
//! token sized by a card's power and toughness, and a copy of a creature that an ability
//! exiles for a turn.
//!
//! [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079

use vellum_card::{Castings, Colors, CounterKind, FaceIx, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const OB: &str = names::OB_NIXILIS_THE_ADVERSARY;
const OPERATIVE: &str = names::UNDERCOVER_OPERATIVE;
const ERRANT: &str = names::ERRANT_STREET_ARTIST;
const SIGIL: &str = names::GRISLY_SIGIL;
const CHAT: &str = names::A_LITTLE_CHAT;

/// A 0/3 creature.
const SENTRY: &str = names::SNUBHORN_SENTRY;
/// A 4/4 creature.
const GEMRAZER: &str = names::GEMRAZER;
/// "You may have this creature enter as a copy of any nonland permanent on the battlefield."
const IMPERSONATOR: &str = names::CLEVER_IMPERSONATOR;
/// "If an effect would put one or more counters on a permanent you control, it puts twice that many
/// of those counters on that permanent instead."
const SEASON: &str = names::DOUBLING_SEASON;
/// "Pyroclasm deals 2 damage to each creature."
const SWEEPER: &str = names::PYROCLASM;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_PYROMANCER;
/// "When this creature enters, exile target nonland card with mana value 3 or less from your
/// graveyard. Copy it, then you may cast the copy without paying its mana cost."
const SHIKO: &str = names::SHIKO_PARAGON_OF_THE_WAY;
/// "Mill two cards, then draw a card."
const NOTE: &str = names::MENTAL_NOTE;
const COUNTER: &str = props::INSTANT.card;
/// A 2/1 creature.
const SAMBAR: &str = props::VANILLA.card;
/// A 3/3 creature.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

const OB_LANDS: [&str; 3] = [names::SWAMP, names::MOUNTAIN, names::MOUNTAIN];

/// Player 0 casts `card` and pays its casualty cost.
const fn with_casualty(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Casualty X, whose copy "isn't legendary and has starting loyalty X" ([CR 702.153a],
/// [CR 707.9b]): "The final set of values for that characteristic becomes part of the copiable values
/// of the copy."
///
/// [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
const CASUALTY_X: &[Scenario] = &[
    // The copy resolves first. The card joins it: only the card is legendary.
    Scenario::new("Ob Nixilis's copy has the sacrificed creature's power as its loyalty")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[OB_LANDS[0], OB_LANDS[1], OB_LANDS[2], SAMBAR])
        .hand(P0, &[OB])
        .actions(&[
            with_casualty(OB),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(OB, 1),
            ME.has_loyalty(OB, 2),
            Resolve,
            ME.controls(OB, 2),
        ]),
    Scenario::new("Ob Nixilis cast without casualty has its printed loyalty and no copy")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[OB_LANDS[0], OB_LANDS[1], OB_LANDS[2], SAMBAR])
        .hand(P0, &[OB])
        .actions(&[
            ME.casts(OB),
            stack(1),
            Resolve,
            ME.has_loyalty(OB, 3),
            ME.controls(SAMBAR, 1),
        ]),
    // X is 0, so the token enters with no loyalty and is put into the graveyard (see CR 704.5i).
    Scenario::new("A creature with power 0 makes a copy of Ob Nixilis that dies at once")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SENTRY])
        .battlefield(P0, &[OB_LANDS[0], OB_LANDS[1], OB_LANDS[2], SENTRY])
        .hand(P0, &[OB])
        .actions(&[
            with_casualty(OB),
            ME.has(Zone::Graveyard, SENTRY, 1),
            Resolve,
            stack(2),
            Resolve,
            stack(1),
            ME.controls(OB, 0),
            Resolve,
            ME.has_loyalty(OB, 3),
        ]),
    // The opponent counters the card with casualty's trigger on the stack, which copies it as it
    // last was. A second counterspell in hand only lets them respond, so that each spell and
    // ability waits to resolve. The token's loyalty is 2 as it is copied, but its starting loyalty is 4.
    Scenario::new("A copy of Ob Nixilis's token has the starting loyalty the token had")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[GEMRAZER, IMPERSONATOR])
        .battlefield(P0, &[OB_LANDS[0], OB_LANDS[1], OB_LANDS[2], GEMRAZER])
        .hand(P0, &[OB])
        .library(P0, &[names::FOREST; 2])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[COUNTER, COUNTER, IMPERSONATOR])
        .library(P1, &[names::FOREST; 2])
        .actions(&[
            with_casualty(OB),
            THEM.casts(COUNTER),
            stack(3),
            Resolve,
            stack(1),
            ME.has(Zone::Graveyard, OB, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.has_loyalty(OB, 4),
            ME.activates(OB, 1),
            Resolve,
            ME.has_loyalty(OB, 2),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(IMPERSONATOR),
            Resolve,
            THEM.picks_up_to(OB),
            THEM.has_loyalty(OB, 4),
            ME.has_loyalty(OB, 2),
        ]),
];

/// "Except it enters with a shield counter on it if you control that creature" ([CR 707.9e]). The
/// sweeper shows which of the two creatures has the counter: it alone survives ([CR 122.1c]): "If
/// damage would be dealt to this permanent, prevent that damage and remove a shield counter from
/// it."
///
/// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
/// [CR 122.1c]: https://yawgatog.com/resources/magic-rules/#R1221c
const COPY_WITH_COUNTER: &[Scenario] = &[
    Scenario::new("Undercover Operative copies your creature with a shield counter")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SWEEPER])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                SAMBAR,
            ],
        )
        .hand(P0, &[OPERATIVE, SWEEPER])
        .actions(&[
            ME.casts(OPERATIVE),
            Resolve,
            ME.picks_up_to(SAMBAR),
            ME.controls(SAMBAR, 2),
            ME.casts(SWEEPER),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
            ME.controls(SAMBAR, 1),
            ME.counters(SAMBAR, CounterKind::Shield, 0),
        ]),
    Scenario::new("Undercover Operative copies an opponent's creature with no counter")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[OPERATIVE])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(OPERATIVE),
            Resolve,
            ME.picks_up_to(WOLF),
            ME.pt(WOLF, 3, 3),
            ME.counters(WOLF, CounterKind::Shield, 0),
        ]),
    // The counter is put on it as it enters, so the enchantment doubles it: one is left.
    Scenario::new("Doubling Season doubles Undercover Operative's shield counter")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SWEEPER, SEASON])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                SAMBAR,
                SEASON,
            ],
        )
        .hand(P0, &[OPERATIVE, SWEEPER])
        .actions(&[
            ME.casts(OPERATIVE),
            Resolve,
            ME.picks_up_to(SAMBAR),
            ME.casts(SWEEPER),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.counters(SAMBAR, CounterKind::Shield, 1),
        ]),
];

/// "Target spell you control that wasn't cast" ([CR 707.10]): "a copy of a spell isn't cast".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const NOT_CAST: &[Scenario] = &[
    // The spell that was cast is no target, and its copy is.
    Scenario::new("Errant copies the copy of a spell and not the spell that was cast")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[CHAT])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                ERRANT,
                SAMBAR,
            ],
        )
        .hand(P0, &[CHAT])
        .library(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::FOREST,
                names::MOUNTAIN,
                WOLF,
                names::ISLAND,
            ],
        )
        .actions(&[
            with_casualty(CHAT),
            stack(2),
            ME.can_activate(ERRANT, false),
            Resolve,
            stack(2),
            ME.can_activate(ERRANT, true),
            ME.activates(ERRANT, 0),
            stack(3),
            Resolve,
            stack(3),
            Resolve,
            ME.picks(names::PLAINS),
            Resolve,
            ME.picks(names::FOREST),
            Resolve,
            ME.picks(WOLF),
            ME.has_cards(Zone::Hand, 3),
        ]),
    // "Copy it, then you may cast the copy": that copy was cast (see CR 707.12).
    Scenario::new("Errant can't copy a copy of a card that was cast")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SHIKO, NOTE])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                ERRANT,
            ],
        )
        .hand(P0, &[SHIKO])
        .graveyard(P0, &[NOTE])
        .library(P0, &[names::PLAINS, names::SWAMP, names::FOREST])
        .actions(&[
            ME.casts(SHIKO),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, NOTE),
            stack(1),
            ME.can_activate(ERRANT, false),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
];

/// "If it was dealt noncombat damage this turn" ([CR 120.2b]): "Damage may be dealt as an effect of
/// a spell or ability." Combat damage does not count, and damage from the spell's own copy does.
///
/// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
const NONCOMBAT_DAMAGE: &[Scenario] = &[
    Scenario::new("Grisly Sigil deals 3 damage to a creature that an ability damaged")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[PINGER, GEMRAZER])
        .battlefield(P0, &[names::SWAMP, PINGER])
        .hand(P0, &[SIGIL])
        .battlefield(P1, &[GEMRAZER])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets(GEMRAZER),
            Resolve,
            ME.casts(SIGIL),
            ME.targets(GEMRAZER),
            Resolve,
            ME.life(23),
            THEM.has(Zone::Graveyard, GEMRAZER, 1),
        ]),
    Scenario::new("Grisly Sigil deals 1 damage to a creature dealt only combat damage")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::SWAMP, SAMBAR])
        .hand(P0, &[SIGIL])
        .library(P0, &[names::FOREST; 2])
        .battlefield(P1, &[WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(SIGIL),
            Resolve,
            ME.life(21),
            THEM.has(Zone::Graveyard, WOLF, 1),
        ]),
    Scenario::new("Grisly Sigil deals 3 damage to a creature that its copy damaged")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[GEMRAZER])
        .battlefield(P0, &[names::SWAMP, SAMBAR])
        .hand(P0, &[SIGIL])
        .battlefield(P1, &[GEMRAZER])
        .actions(&[
            with_casualty(SIGIL),
            ME.targets(GEMRAZER),
            Resolve,
            Resolve,
            ME.life(21),
            THEM.controls(GEMRAZER, 1),
            Resolve,
            ME.life(24),
            THEM.has(Zone::Graveyard, GEMRAZER, 1),
        ]),
];

const SEPARATOR: &str = names::SOUL_SEPARATOR;
const THIEF: &str = names::IDENTITY_THIEF;
/// A 2/5 creature.
const CARP: &str = names::ANCIENT_CARP;
/// "Lhurgoyf's power is equal to the number of creature cards in all graveyards and its
/// toughness is equal to that number plus 1."
const GOYF: &str = names::LHURGOYF;
/// "Lord of Extinction's power and toughness are each equal to the number of cards in all
/// graveyards."
const EXTINCTION: &str = names::LORD_OF_EXTINCTION;
const EXTINCTION_GRAVEYARD: [&str; 149] = {
    let mut cards = [names::PLAINS; 149];
    cards[0] = EXTINCTION;
    cards
};
/// "Create a token that's a copy of target creature you control."
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const ZOMBIE: &str = "Zombie Token";
const SOLDIER: &str = "Soldier Token";
const BLACK: Colors = Colors::BLACK;

/// Soul Separator's two tokens: "except it's 1/1, it's a Spirit ..." changes only the copy, and
/// the Zombie takes the card's own numbers ([CR 111.3]): "The characteristic values defined this
/// way are functionally equivalent to the characteristic values that are printed on a card; for
/// example, they define the token's copiable values."
///
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
const SIZED_BY_A_CARD: &[Scenario] = &[
    Scenario::new("Soul Separator makes a 1/1 Spirit copy and a 2/5 black Zombie")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                SEPARATOR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[CARP])
        .actions(&[
            ME.activates(SEPARATOR, 0),
            Resolve,
            ME.has(Zone::Exile, CARP, 1),
            ME.token_pt(CARP, 1, 1),
            ME.has_subtype(CARP, Subtype::Spirit, true),
            ME.token_pt(ZOMBIE, 2, 5),
            ME.colored(Zone::Battlefield, ZOMBIE, BLACK),
            ME.has_subtype(ZOMBIE, Subtype::Spirit, false),
        ]),
    // Two creature cards are in graveyards as Lhurgoyf is read, and one after it is exiled.
    Scenario::new("Soul Separator's Zombie keeps the size Lhurgoyf had in the graveyard")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[GOYF])
        .battlefield(
            P0,
            &[
                SEPARATOR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[GOYF])
        .graveyard(P1, &[CARP])
        .actions(&[
            ME.activates(SEPARATOR, 0),
            Resolve,
            ME.token_pt(GOYF, 1, 1),
            ME.token_pt(ZOMBIE, 2, 3),
        ]),
    // 149 cards start in the graveyard plus the sacrificed Soul Separator make 150; the game is
    // dealt in Large and the Zombie keeps Lord of Extinction's full 150/150 instead of 127/127.
    Scenario::new("Soul Separator's Zombie keeps power and toughness above 127")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[EXTINCTION])
        .battlefield(
            P0,
            &[
                SEPARATOR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &EXTINCTION_GRAVEYARD)
        .actions(&[
            ME.activates(SEPARATOR, 0),
            Resolve,
            ME.token_pt(EXTINCTION, 1, 1),
            ME.token_pt(ZOMBIE, 150, 150),
        ]),
    Scenario::new("Doubling Season doubles both of Soul Separator's tokens")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[SEASON])
        .battlefield(
            P0,
            &[
                SEPARATOR,
                SEASON,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[CARP])
        .actions(&[
            ME.activates(SEPARATOR, 0),
            Resolve,
            ME.controls(CARP, 2),
            ME.controls(ZOMBIE, 2),
            ME.token_pt(ZOMBIE, 2, 5),
        ]),
    // A copy of the Zombie with no power or toughness of its own would die at once.
    Scenario::new("A copy of Soul Separator's Zombie has its power and toughness")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[COUNTERPART])
        .battlefield(
            P0,
            &[
                SEPARATOR,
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
        .graveyard(P0, &[CARP])
        .hand(P0, &[COUNTERPART])
        .actions(&[
            ME.activates(SEPARATOR, 0),
            Resolve,
            ME.casts(COUNTERPART),
            ME.targets(ZOMBIE),
            Resolve,
            ME.controls(ZOMBIE, 2),
        ]),
    // The first to resolve exiles the card, so the other has no legal target and makes nothing.
    Scenario::new("The second Soul Separator fizzles once its card is gone")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                SEPARATOR,
                SEPARATOR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[CARP])
        .actions(&[
            ME.activates(SEPARATOR, 0),
            ME.activates(SEPARATOR, 0),
            Resolve,
            Resolve,
            ME.controls(CARP, 1),
            ME.controls(ZOMBIE, 1),
        ]),
];

/// "Return the exiled card to the battlefield under its owner's control at the beginning of the
/// next end step": a delayed triggered ability ([CR 603.7a]) that finds the card only while it is
/// the object that was exiled ([CR 400.7]).
///
/// [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const EXILED_FOR_A_TURN: &[Scenario] = &[
    Scenario::new("Identity Thief becomes the creature it exiles until the turn ends")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[THIEF])
        .battlefield(P1, &[WOLF])
        .library(P0, &[names::FOREST; 2])
        .library(P1, &[names::FOREST; 2])
        .actions(&[
            ME.attacks_with(THIEF),
            Resolve,
            ME.yes(),
            ME.pt(WOLF, 3, 3),
            THEM.has(Zone::Exile, WOLF, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(WOLF, 1),
            ME.controls(WOLF, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(THIEF, 0, 3),
        ]),
    Scenario::new("Identity Thief that declines exiles nothing and copies nothing")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[THIEF])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.attacks_with(THIEF),
            Resolve,
            ME.no(),
            ME.pt(THIEF, 0, 3),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Identity Thief returns a borrowed creature to its owner")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[names::ACT_OF_TREASON])
        .battlefield(
            P0,
            &[THIEF, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[names::ACT_OF_TREASON])
        .battlefield(P1, &[WOLF])
        .library(P0, &[names::FOREST; 2])
        .library(P1, &[names::FOREST; 2])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THIEF),
            ME.done_attacking(),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Identity Thief can't exile a token")
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(P0, &[THIEF, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::RAISE_THE_ALARM])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THIEF),
            // The one nontoken creature is the only target, so it is taken without asking.
            Resolve,
            ME.yes(),
            // With nothing to decide, the game would run on past the card's return.
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(SOLDIER, 2),
            THEM.has(Zone::Exile, WOLF, 1),
            ME.controls(SOLDIER, 2),
        ]),
    Scenario::new("The card Identity Thief exiled returns after the Thief has died")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .interaction(&[names::MURDER])
        .battlefield(P0, &[THIEF, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.passes(),
            ME.attacks_with(THIEF),
            Resolve,
            ME.yes(),
            ME.casts(names::MURDER),
            Resolve,
            ME.has(Zone::Graveyard, THIEF, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(WOLF, 1),
        ]),
    // Riftsweeper's owner-shuffles-it takes the card out of exile, so nothing returns.
    Scenario::new("Identity Thief doesn't return a card that left exile")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .interaction(&[names::RIFTSWEEPER])
        .battlefield(P0, &[THIEF, names::FOREST, names::FOREST])
        .hand(P0, &[names::RIFTSWEEPER])
        .battlefield(P1, &[WOLF])
        .library(P1, &[names::FOREST; 2])
        .actions(&[
            ME.attacks_with(THIEF),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(names::RIFTSWEEPER),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            THEM.controls(WOLF, 0),
            THEM.has(Zone::Exile, WOLF, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (OB, CASUALTY_X),
    (OPERATIVE, COPY_WITH_COUNTER),
    (ERRANT, NOT_CAST),
    (SIGIL, NONCOMBAT_DAMAGE),
    (SEPARATOR, SIZED_BY_A_CARD),
    (THIEF, EXILED_FOR_A_TURN),
];
