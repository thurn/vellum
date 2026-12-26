//! What cards do with face-down permanents besides manifesting them
//! ([CR 708](https://yawgatog.com/resources/magic-rules/#R708)): an effect turns one face up or down, an
//! Aura keeps one face down, a condition asks whether one entered or was turned up this turn, and
//! an ability triggers on manifesting dread
//! ([CR 701.62b](https://yawgatog.com/resources/magic-rules/#R70162b)). Also a card that names the
//! face-up cards in exile ([CR 406.3](https://yawgatog.com/resources/magic-rules/#R4063)), and a morph
//! cost paid by showing a card ([CR 702.37e](https://yawgatog.com/resources/magic-rules/#R70237e)).

use vellum_card::{Castings, Colors, CounterKind, DecisionKind, FaceIx, Subtype, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DREAD: &str = names::MANIFEST_DREAD;
const SHRIEKER: &str = names::HAUNTWOODS_SHRIEKER;
const SCREAM: &str = names::UNABLE_TO_SCREAM;
const BOOKWORM: &str = names::OBLIVIOUS_BOOKWORM;
const ANALYST: &str = names::PARANORMAL_ANALYST;
const ONSLAUGHT: &str = names::VALGAVOTHS_ONSLAUGHT;
const FOOTAGE: &str = names::FOUND_FOOTAGE;
const NEGOTIATION: &str = names::BINDING_NEGOTIATION;
/// "Foretell {W}": exiled face down from its owner's hand for {2}.
const FORETOLD: &str = names::KAYAS_ONSLAUGHT;
const IXIDRON: &str = names::IXIDRON;
const PAINTER: &str = names::PAINTERS_SERVANT;
const OKO: &str = names::OKO_THIEF_OF_CROWNS;
const GEMRAZER: &str = names::GEMRAZER;
const SOLDIER: &str = "Soldier Token";
const SWAMP: &str = names::SWAMP;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const TEZZERET: &str = names::TEZZERET_CRUEL_MACHINIST;
const INSTANT: &str = props::INSTANT.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const ROOST: &str = names::WATCHER_OF_THE_ROOST;
const LIONS: &str = names::SAVANNAH_LIONS;
/// White and green, so a white card.
const GOLD: &str = props::GREEN_WHITE_CREATURE.card;

/// "Reveal target face-down permanent. If it's a creature card, you may turn it face up."
pub const TURNED_UP: &[Scenario] = &[
    Scenario::new("Hauntwoods Shrieker turns a creature card face up for nothing more")
        .interaction(&[DREAD])
        .battlefield(P0, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.pt(VANILLA, 2, 2),
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.yes(),
            ME.face_down(VANILLA, 0),
            ME.controls(VANILLA, 1),
            ME.pt(VANILLA, 2, 1),
        ]),
    Scenario::new("Hauntwoods Shrieker may leave the creature card it reveals face down")
        .interaction(&[DREAD])
        .battlefield(P0, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.no(),
            ME.face_down(VANILLA, 1),
        ]),
    // The face-down permanent is a creature, but its card isn't a creature card.
    Scenario::new("Hauntwoods Shrieker leaves an instant card face down and asks nothing")
        .interaction(&[DREAD])
        .battlefield(P0, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(INSTANT),
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.face_down(INSTANT, 1),
            stack(0),
        ]),
];

/// "As this creature enters, turn all other nontoken creatures face down."
pub const TURNED_DOWN: &[Scenario] = &[
    Scenario::new("Ixidron turns down each player's creatures but no token, and counts them")
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                VANILLA,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[names::RAISE_THE_ALARM, IXIDRON])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(VANILLA, 1),
            THEM.face_down(BEARS, 1),
            ME.controls(SOLDIER, 2),
            ME.face_down(IXIDRON, 0),
            ME.pt(IXIDRON, 2, 2),
        ]),
    // The ruling: a creature with "whenever another creature enters" is face down before
    // Ixidron enters, so it doesn't trigger.
    Scenario::new("A creature Ixidron turns face down doesn't see it enter")
        .interaction(&[names::SOUL_WARDEN])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, names::SOUL_WARDEN],
        )
        .hand(P0, &[IXIDRON])
        .actions(&[ME.casts(IXIDRON), Resolve, stack(0), ME.life(20)]),
    // CR 708.2a: the 2/2 is the creature's copiable values, so an effect that sets its base
    // power and toughness still applies, though it began before the creature was turned down.
    Scenario::new("An Elk that Ixidron turns face down is still a green 3/3")
        .interaction(&[OKO])
        .battlefield(P0, &[OKO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, VANILLA])
        .hand(P0, &[IXIDRON])
        .actions(&[
            ME.activates(OKO, 1),
            Resolve,
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.colored(Zone::Battlefield, VANILLA, Colors::GREEN),
            ME.pt(VANILLA, 3, 3),
        ]),
    // Ixidron enters too late to affect a creature that enters with it.
    Scenario::new("Ixidron leaves a creature that enters with it face up")
        .interaction(&[names::RISE_OF_THE_DARK_REALMS])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS,
            ],
        )
        .graveyard(P0, &[IXIDRON, VANILLA])
        .hand(P0, &[names::RISE_OF_THE_DARK_REALMS])
        .actions(&[
            ME.casts(names::RISE_OF_THE_DARK_REALMS),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(VANILLA, 0),
            ME.pt(IXIDRON, 1, 1),
        ]),
    // The copiable values of the creature turned down are those of a nameless 2/2, so the token
    // is not another copy of the card.
    Scenario::new("A copy of a creature Ixidron turned face down is a nameless 2/2")
        .interaction(&[names::QUASIDUPLICATE])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, VANILLA,
            ],
        )
        .hand(P0, &[IXIDRON, names::QUASIDUPLICATE])
        .actions(&[
            ME.casts(IXIDRON),
            Resolve,
            ME.casts(names::QUASIDUPLICATE),
            ME.targets(VANILLA),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.has_cards(Zone::Battlefield, 11),
            ME.pt(IXIDRON, 1, 1),
        ]),
    // CR 708.2b: "A face-down permanent can't be turned face down." So the creature is still
    // manifested and turns up for its mana cost.
    Scenario::new("A manifested creature is still manifested after Ixidron enters")
        .interaction(&[DREAD])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[DREAD, IXIDRON])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.pt(IXIDRON, 1, 1),
            Action::TurnFaceUp {
                player: P0,
                card: VANILLA,
            },
            ME.face_down(VANILLA, 0),
            ME.controls(IXIDRON, 0),
        ]),
    // Painter's color effect has Painter's timestamp and Oko's its own, both in layer 5. Turning
    // face up gives Painter a later timestamp than Oko's effect (CR 613.7f), so its color is
    // added after Oko's sets green. Oko's still takes its abilities away, in layer 6.
    Scenario::new("An Elk Painter's Servant is its chosen color only once turned down and up")
        .interaction(&[PAINTER, OKO, SHRIEKER])
        .battlefield(
            P0,
            &[
                OKO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
                FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[PAINTER, IXIDRON, SHRIEKER])
        .actions(&[
            ME.casts(PAINTER),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            ME.activates(OKO, 1),
            Resolve,
            ME.colored(Zone::Battlefield, PAINTER, Colors::GREEN),
            ME.colored(Zone::Battlefield, FOREST, Colors::BLUE),
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(PAINTER, 1),
            ME.colored(Zone::Battlefield, FOREST, Colors::NONE),
            ME.casts(SHRIEKER),
            Resolve,
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.yes(),
            ME.face_down(PAINTER, 0),
            ME.pt(PAINTER, 3, 3),
            ME.has_subtype(PAINTER, Subtype::Elk, true),
            ME.colored(
                Zone::Battlefield,
                PAINTER,
                Colors::GREEN.union(Colors::BLUE),
            ),
            ME.colored(Zone::Battlefield, FOREST, Colors::BLUE),
        ]),
    // CR 731.2f: "If a merged permanent is turned face down, each face-up component that
    // represents it is turned face down." So the creature loses the reach and trample it has
    // from Gemrazer under it, which the state the oracles compare at the end shows.
    Scenario::new("Ixidron turns down every card of a merged creature")
        .interaction(&[GEMRAZER])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, VANILLA,
            ],
        )
        .hand(P0, &[GEMRAZER, IXIDRON])
        .actions(&[
            // For its mutate cost.
            Action::Cast {
                player: P0,
                card: GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.no(),
            ME.casts(IXIDRON),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.pt(VANILLA, 2, 2),
            ME.pt(IXIDRON, 1, 1),
        ]),
];

/// "As long as enchanted creature is face down, it can't be turned face up."
pub const KEPT_DOWN: &[Scenario] = &[
    Scenario::new("Unable to Scream keeps Hauntwoods Shrieker from turning a creature face up")
        .interaction(&[DREAD, SHRIEKER])
        .battlefield(P0, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[DREAD, SCREAM])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.casts(SCREAM),
            ME.targets(VANILLA),
            Resolve,
            ME.pt(VANILLA, 0, 2),
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.pt(VANILLA, 0, 2),
        ]),
    Scenario::new("Unable to Scream makes a face-up creature a 0/2 Toy with no abilities")
        .interaction(&[names::SERRA_ANGEL])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[names::SERRA_ANGEL])
        .hand(P0, &[SCREAM])
        .actions(&[
            ME.casts(SCREAM),
            Resolve,
            THEM.pt(names::SERRA_ANGEL, 0, 2),
            THEM.creature(names::SERRA_ANGEL, true),
            THEM.has_subtype(names::SERRA_ANGEL, Subtype::Toy, true),
            THEM.has_subtype(names::SERRA_ANGEL, Subtype::Angel, true),
        ]),
];

/// "Discard a card unless a permanent entered the battlefield face down under your control this
/// turn or you turned a permanent face up this turn."
pub const PLAYED_FACE_DOWN: &[Scenario] = &[
    Scenario::new("Oblivious Bookworm discards after a turn with nothing face down")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[BOOKWORM])
        .hand(P0, &[BEARS])
        .library(P0, &[VANILLA, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ChooseObject, BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, VANILLA, 1),
        ]),
    Scenario::new("Oblivious Bookworm keeps its card after a permanent entered face down")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[DREAD])
        .battlefield(P0, &[BOOKWORM, FOREST, FOREST])
        .hand(P0, &[DREAD, BEARS])
        .library(P0, &[VANILLA, INSTANT, ISLAND, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(INSTANT),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            stack(0),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Oblivious Bookworm keeps its card after a permanent was turned face up")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[BOOKWORM, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(BEARS).manifested()])
        .hand(P0, &[VANILLA])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            stack(0),
            ME.has(Zone::Hand, VANILLA, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    // A permanent an opponent manifested is not one under your control.
    Scenario::new("Oblivious Bookworm discards when only an opponent manifested")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[names::RANSOM_NOTE])
        .battlefield(P0, &[BOOKWORM])
        .battlefield(P1, &[names::RANSOM_NOTE, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[VANILLA, ISLAND])
        .library(P1, &[INSTANT, FOREST])
        .actions(&[
            THEM.activates(names::RANSOM_NOTE, 1),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.face_down(INSTANT, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ChooseObject, BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "Whenever you manifest dread, put a card you put into your graveyard this way into your hand."
pub const TRIGGERS: &[Scenario] = &[
    Scenario::new("Paranormal Analyst takes the card that wasn't manifested")
        .interaction(&[DREAD])
        .battlefield(P0, &[ANALYST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .graveyard(P0, &[BEARS])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            ME.has(Zone::Graveyard, INSTANT, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, INSTANT, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Two Paranormal Analysts take one card between them")
        .interaction(&[DREAD])
        .battlefield(P0, &[ANALYST, ANALYST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .graveyard(P0, &[BEARS])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(VANILLA),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, INSTANT, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // Grafdigger's Cage keeps both cards from entering, so both are put into the graveyard and
    // the player chooses one.
    Scenario::new("Paranormal Analyst takes one of two cards that couldn't be manifested")
        .interaction(&[DREAD, names::GRAFDIGGERS_CAGE])
        .battlefield(P0, &[ANALYST, FOREST, FOREST])
        .battlefield(P1, &[names::GRAFDIGGERS_CAGE])
        .hand(P0, &[DREAD])
        .library(P0, &[VANILLA, INSTANT, ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.has(Zone::Graveyard, VANILLA, 1),
            ME.has(Zone::Graveyard, INSTANT, 1),
            Resolve,
            ME.picks(VANILLA),
            ME.has(Zone::Hand, VANILLA, 1),
            ME.has(Zone::Graveyard, INSTANT, 1),
        ]),
    // CR 701.62b: it triggers "even if some or all of those actions were impossible."
    Scenario::new("Paranormal Analyst triggers on manifesting dread with an empty library")
        .interaction(&[DREAD])
        .battlefield(P0, &[ANALYST, FOREST, FOREST])
        .hand(P0, &[DREAD])
        .graveyard(P0, &[BEARS])
        .library(P0, &[])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "Manifest dread X times, then put X +1/+1 counters on each of those creatures."
pub const TIMES: &[Scenario] = &[
    Scenario::new("Valgavoth's Onslaught for two manifests dread twice")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[ONSLAUGHT])
        .library(P0, &[VANILLA, INSTANT, BEARS, ISLAND, FOREST])
        .actions(&[
            ME.casts(ONSLAUGHT),
            ME.x(2),
            Resolve,
            ME.picks(VANILLA),
            ME.picks(BEARS),
            ME.face_down(VANILLA, 1),
            ME.face_down(BEARS, 1),
            ME.counters(VANILLA, CounterKind::PlusOne, 2),
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.pt(VANILLA, 4, 4),
            ME.has(Zone::Graveyard, INSTANT, 1),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.library_top(&[FOREST]),
        ]),
    Scenario::new("Valgavoth's Onslaught for zero does nothing")
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ONSLAUGHT])
        .library(P0, &[VANILLA, INSTANT])
        .actions(&[
            ME.casts(ONSLAUGHT),
            Resolve,
            ME.has_cards(Zone::Library, 2),
            ME.has(Zone::Graveyard, ONSLAUGHT, 1),
        ]),
];

/// "You may look at face-down creatures your opponents control any time." What a player may look
/// at is no part of a scenario's assertions: `vellum_rules_tests`' `face_down_effects` reads it.
/// This one plays an opponent's face-down creature beside the artifact.
pub const LOOKED_AT: &[Scenario] =
    &[
        Scenario::new("Found Footage is on the battlefield as an opponent manifests a creature")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[DREAD])
            .battlefield(P0, &[FOOTAGE])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[DREAD])
            .library(P1, &[VANILLA, INSTANT, ISLAND])
            .actions(&[
                THEM.casts(DREAD),
                Resolve,
                THEM.picks(VANILLA),
                THEM.face_down(VANILLA, 1),
                THEM.pt(VANILLA, 2, 2),
            ]),
    ];

/// "You may put a face-up exiled card they own into their graveyard." A foretold card is exiled
/// face down (see CR 702.143a), and a card of another player is not theirs.
pub const FACE_UP_IN_EXILE: &[Scenario] = &[
    Scenario::new("Binding Negotiation discards the nonland card you choose")
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[NEGOTIATION])
        .hand(P1, &[VANILLA, ISLAND])
        .exile(P1, &[INSTANT])
        .actions(&[
            ME.casts(NEGOTIATION),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, VANILLA, 1),
            THEM.has(Zone::Exile, INSTANT, 1),
        ]),
    Scenario::new("Binding Negotiation puts an exiled card of a player with only lands in hand")
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[NEGOTIATION])
        .exile(P0, &[VANILLA])
        .hand(P1, &[ISLAND])
        .exile(P1, &[INSTANT, FOREST])
        .actions(&[
            ME.casts(NEGOTIATION),
            Resolve,
            ME.yes(),
            // The two cards they own, not the one you own.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(INSTANT),
            THEM.has(Zone::Graveyard, INSTANT, 1),
            THEM.has(Zone::Exile, FOREST, 1),
            ME.has(Zone::Exile, VANILLA, 1),
        ]),
    Scenario::new("Binding Negotiation may choose no card in hand and then no exiled card")
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[NEGOTIATION])
        .hand(P1, &[VANILLA])
        .exile(P1, &[INSTANT])
        .actions(&[
            ME.casts(NEGOTIATION),
            Resolve,
            ME.no(),
            ME.no(),
            THEM.has(Zone::Hand, VANILLA, 1),
            THEM.has(Zone::Exile, INSTANT, 1),
        ]),
    Scenario::new("Binding Negotiation can't take a foretold card")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[FORETOLD])
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[NEGOTIATION])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[FORETOLD])
        .exile(P1, &[INSTANT])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.activates(FORETOLD, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.casts(NEGOTIATION),
            Resolve,
            // The Instant is the only card to choose, so it is not asked which.
            ME.yes(),
            THEM.has(Zone::Graveyard, INSTANT, 1),
            THEM.has(Zone::Exile, FORETOLD, 1),
        ]),
];

const SEVEN_LOYALTY: &[Permanent] = &[Permanent::new(TEZZERET).counters(CounterKind::Loyalty, 7)];

/// "Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact
/// creatures."
pub const PUT_DOWN_AS_ARTIFACTS: &[Scenario] = &[
    Scenario::new("Tezzeret puts a land, an instant and a creature face down as 5/5 creatures")
        .permanents(P0, SEVEN_LOYALTY)
        .hand(P0, &[FOREST, INSTANT, BEARS, ISLAND])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.picks_up_to(INSTANT),
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            ME.face_down(FOREST, 1),
            ME.face_down(INSTANT, 1),
            ME.face_down(BEARS, 1),
            ME.pt(FOREST, 5, 5),
            ME.pt(INSTANT, 5, 5),
            ME.pt(BEARS, 5, 5),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    // CR 708.2: the effect lists no color, so the card has none.
    Scenario::new("A creature card that Tezzeret put face down is colorless")
        .permanents(P0, SEVEN_LOYALTY)
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.colored(Zone::Battlefield, BEARS, Colors::NONE),
        ]),
    Scenario::new("Tezzeret puts no card onto the battlefield")
        .permanents(P0, SEVEN_LOYALTY)
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, TEZZERET, 1),
        ]),
    // It is an artifact as well as a creature, and the card is revealed as it leaves.
    Scenario::new("Shatter destroys a creature card that Tezzeret put face down")
        .interaction(&[names::SHATTER])
        .permanents(P0, SEVEN_LOYALTY)
        .hand(P0, &[BEARS])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[names::SHATTER])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.picks_up_to(BEARS),
            THEM.casts(names::SHATTER),
            // No player has an answer to it, so it resolves.
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // The ruling: the token "has the same characteristics as the face-down creature ... even
    // though the copy is face up."
    Scenario::new("A copy of a card that Tezzeret put face down is another creature")
        .interaction(&[names::QUASIDUPLICATE])
        .permanents(P0, SEVEN_LOYALTY)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, VANILLA])
        .hand(P0, &[BEARS, names::QUASIDUPLICATE])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            ME.casts(names::QUASIDUPLICATE),
            ME.targets(BEARS),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.pt(BEARS, 5, 5),
            // Three lands, the other creature, the face-down card and the token.
            ME.has_cards(Zone::Battlefield, 6),
        ]),
    Scenario::new("An opponent takes control of a card that Tezzeret put face down")
        .interaction(&[names::CONTROL_MAGIC])
        .permanents(P0, SEVEN_LOYALTY)
        .hand(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, VANILLA])
        .hand(P1, &[names::CONTROL_MAGIC])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.picks_up_to(BEARS),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::CONTROL_MAGIC),
            THEM.targets(BEARS),
            Resolve,
            THEM.face_down(BEARS, 1),
            THEM.pt(BEARS, 5, 5),
        ]),
    // The ruling: "It will be a noncreature artifact during your untap step."
    Scenario::new("Tezzeret's artifact is a creature until his controller's next turn")
        .battlefield(P0, &[TEZZERET, ARTIFACT])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(TEZZERET, 1),
            Resolve,
            ME.pt(ARTIFACT, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.pt(ARTIFACT, 5, 5),
            advance_to(3, TurnStep::Upkeep),
            ME.creature(ARTIFACT, false),
        ]),
];

/// "Morph—Reveal a white card in your hand." The card shown stays in the hand, and any white
/// card pays, a second copy of the card itself or one of two colors included.
pub const REVEALED_TO_TURN_UP: &[Scenario] = &[
    Scenario::new("Watcher of the Roost turns up for a white card shown from its player's hand")
        .hand(P0, &[ROOST, LIONS, BEARS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(ROOST, FaceIx::DOWN),
            Resolve,
            ME.pt(ROOST, 2, 2),
            Action::TurnFaceUp {
                player: P0,
                card: ROOST,
            },
            ME.face_down(ROOST, 0),
            ME.pt(ROOST, 2, 1),
            ME.has(Zone::Hand, LIONS, 1),
            Resolve,
            ME.life(22),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Watcher of the Roost's player picks which of two white cards to show")
        .hand(P0, &[ROOST, LIONS, GOLD])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(ROOST, FaceIx::DOWN),
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: ROOST,
            },
            ME.picks(GOLD),
            ME.face_down(ROOST, 0),
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            ME.life(22),
        ]),
    Scenario::new("Watcher of the Roost turns up in response to a spell that still resolves")
        .interaction(&[names::LIGHTNING_BOLT])
        .permanents(P0, &[Permanent::new(ROOST).face_down()])
        .hand(P0, &[LIONS])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(ROOST),
            Action::TurnFaceUp {
                player: P0,
                card: ROOST,
            },
            // The trigger goes above the Bolt and resolves first.
            ME.life(22),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, ROOST, 1),
        ]),
    // The new controller pays, from their own hand.
    Scenario::new("An opponent who takes control of a face-down Watcher shows their own card")
        .interaction(&[names::CONTROL_MAGIC])
        .permanents(P0, &[Permanent::new(ROOST).face_down()])
        .hand(P0, &[LIONS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[names::CONTROL_MAGIC, GOLD])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(names::CONTROL_MAGIC),
            Resolve,
            THEM.face_down(ROOST, 1),
            Action::TurnFaceUp {
                player: P1,
                card: ROOST,
            },
            THEM.face_down(ROOST, 0),
            THEM.has(Zone::Hand, GOLD, 1),
            Resolve,
            THEM.life(22),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHRIEKER, TURNED_UP),
    (IXIDRON, TURNED_DOWN),
    (SCREAM, KEPT_DOWN),
    (BOOKWORM, PLAYED_FACE_DOWN),
    (ANALYST, TRIGGERS),
    (ONSLAUGHT, TIMES),
    (FOOTAGE, LOOKED_AT),
    (NEGOTIATION, FACE_UP_IN_EXILE),
    (TEZZERET, PUT_DOWN_AS_ARTIFACTS),
    (ROOST, REVEALED_TO_TURN_UP),
];
