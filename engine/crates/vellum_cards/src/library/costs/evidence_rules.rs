//! Evidence in place of a mana cost, evidence of what a spell targets, evidence that a mana ability
//! collects, the cards a cost exiled as the ones "exiled with" its source, and the names that
//! resolved effects give (see CR 701.59a, see CR 118.9, see CR 607.2a and see CR 612.8).

use vellum_engine::card::{Castings, Colors, FaceIx, ManaColor, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::tokens::CLUE_TOKEN;
use crate::{names, props};

const UNRAVELER: &str = names::CONSPIRACY_UNRAVELER;
const NECROPSY: &str = names::URGENT_NECROPSY;
const CRYPTEX: &str = names::CRYPTEX;
const VOLTSTRIDER: &str = names::KYLOXS_VOLTSTRIDER;
const HERO: &str = names::TENTH_DISTRICT_HERO;
const EXAMINER: &str = names::EVIDENCE_EXAMINER;
const BITE: &str = names::BITE_DOWN_ON_CRIME;
const COUNTER: &str = props::INSTANT.card;
/// Mana value 6.
const DJINN: &str = names::MAHAMOTI_DJINN;
/// Mana value 3.
const FLIER: &str = props::FLIER.card;
/// Mana value 2.
const VANILLA: &str = props::VANILLA.card;
/// Mana value 1.
const ARTIFACT: &str = props::ARTIFACT.card;
const DIVINATION: &str = names::DIVINATION;
/// A creature card (mana value 3) whose Adventure, Stomp, is an instant.
const GIANT: &str = names::BONECRUSHER_GIANT;
/// A modal double-faced card (mana value 3): a creature whose back face is a sorcery.
const WEAVER: &str = names::SELFLESS_GLYPHWEAVER_DEADLY_VANITY;

const fn casts_for_evidence(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: costs.with_keyed(3),
    }
}

/// Whether `player` may cast `card` from their hand.
const fn in_hand(player: Seat, card: &'static str, available: bool) -> Action {
    Action::Assert {
        assertion: Assertion::CastAvailable {
            player,
            zone: Zone::Hand,
            card,
            available,
        },
    }
}

/// "You may collect evidence 10 rather than pay the mana cost for spells you cast."
pub const INSTEAD: &[Scenario] = &[
    Scenario::new("Conspiracy Unraveler casts a spell for evidence 10 and no mana")
        .interaction(&[DJINN])
        .hand(P0, &[FLIER])
        .battlefield(P0, &[UNRAVELER])
        .graveyard(P0, &[DJINN, DJINN])
        .actions(&[
            casts_for_evidence(FLIER, Castings::NONE),
            ME.has(Zone::Exile, DJINN, 2),
            Resolve,
            ME.controls(FLIER, 1),
        ]),
    Scenario::new("Conspiracy Unraveler offers no evidence to its controller's opponent")
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P1, &[FLIER, names::ISLAND])
        .battlefield(P0, &[UNRAVELER])
        .graveyard(P1, &[DJINN, DJINN])
        .actions(&[in_hand(P1, FLIER, false)]),
    Scenario::new("Conspiracy Unraveler takes a graveyard of exactly 10")
        .hand(P0, &[FLIER])
        .battlefield(P0, &[UNRAVELER])
        .graveyard(P0, &[DJINN, FLIER, ARTIFACT])
        .actions(&[in_hand(P0, FLIER, true)]),
    Scenario::new("Conspiracy Unraveler takes no graveyard of 9")
        .hand(P0, &[FLIER, names::ISLAND])
        .battlefield(P0, &[UNRAVELER])
        .graveyard(P0, &[DJINN, FLIER])
        .actions(&[in_hand(P0, FLIER, false)]),
    // Each evidence takes its own cards, and "whenever you collect evidence" sees both.
    Scenario::new("Conspiracy Unraveler's evidence 10 and a spell's own evidence 6 are two")
        .interaction(&[DJINN, BITE, EXAMINER])
        .hand(P0, &[BITE])
        .battlefield(P0, &[UNRAVELER, EXAMINER])
        .battlefield(P1, &[FLIER])
        .graveyard(P0, &[DJINN, DJINN, DJINN])
        .actions(&[
            casts_for_evidence(BITE, Castings::only(0)),
            ME.targets(EXAMINER),
            ME.has(Zone::Exile, DJINN, 3),
            stack(3),
            Resolve,
            Resolve,
            ME.controls(CLUE_TOKEN, 2),
            Resolve,
            THEM.controls(FLIER, 0),
        ]),
];

/// "As an additional cost to cast this spell, collect evidence X, where X is the total mana value
/// of the permanents this spell targets."
pub const OF_TARGETS: &[Scenario] = &[
    Scenario::new("Urgent Necropsy exiles the mana value of the permanents it destroys")
        .interaction(&[DJINN])
        .hand(P0, &[NECROPSY])
        .battlefield(
            P0,
            &[names::SWAMP, names::FOREST, names::SWAMP, names::FOREST],
        )
        .battlefield(P1, &[ARTIFACT, FLIER, DJINN])
        .graveyard(P0, &[FLIER, ARTIFACT])
        .actions(&[
            ME.casts(NECROPSY),
            ME.target_count(1),
            ME.target_count(1),
            // The Djinn's 6 beside the artifact's 1 is more than the graveyard's 4.
            ME.has(Zone::Exile, FLIER, 1),
            ME.has(Zone::Exile, ARTIFACT, 1),
            Resolve,
            THEM.controls(ARTIFACT, 0),
            THEM.controls(FLIER, 0),
            THEM.controls(DJINN, 1),
        ]),
    Scenario::new("Urgent Necropsy with no target collects evidence 0")
        .interaction(&[EXAMINER])
        .hand(P0, &[NECROPSY])
        .battlefield(
            P0,
            &[
                EXAMINER,
                names::SWAMP,
                names::FOREST,
                names::SWAMP,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(NECROPSY),
            stack(2),
            Resolve,
            ME.controls(CLUE_TOKEN, 1),
            Resolve,
            ME.has(Zone::Graveyard, NECROPSY, 1),
        ]),
];

/// "{T}, Collect evidence 3: Add one mana of any color. Put an unlock counter on this artifact."
pub const FOR_MANA: &[Scenario] = &[
    Scenario::new("Cryptex exiles a card for one mana and gets an unlock counter")
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .battlefield(P0, &[CRYPTEX])
        .graveyard(P0, &[FLIER])
        .actions(&[
            ME.activates(CRYPTEX, 0),
            ME.chooses_color(Colors::BLUE),
            stack(0),
            ME.mana(ManaColor::Blue, 1),
            ME.has(Zone::Exile, FLIER, 1),
            ME.counters(CRYPTEX, CounterKind::Unlock, 1),
        ]),
    Scenario::new("Cryptex pays for a spell as it is cast")
        .hand(P0, &[ARTIFACT])
        .battlefield(P0, &[CRYPTEX])
        .graveyard(P0, &[FLIER])
        .actions(&[
            ME.casts(ARTIFACT),
            ME.has(Zone::Exile, FLIER, 1),
            ME.counters(CRYPTEX, CounterKind::Unlock, 1),
            ME.tapped(CRYPTEX, 1),
            Resolve,
            ME.controls(ARTIFACT, 1),
        ]),
    Scenario::new("Cryptex with five unlock counters is sacrificed for three cards")
        .permanents(
            P0,
            &[Permanent::new(CRYPTEX).counters(CounterKind::Unlock, 5)],
        )
        .library(P0, &[names::PLAINS; 5])
        .actions(&[
            ME.activates(CRYPTEX, 1),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, names::PLAINS, 3),
            ME.has(Zone::Graveyard, CRYPTEX, 1),
        ]),
    Scenario::new("Cryptex with four unlock counters is not sacrificed")
        .permanents(
            P0,
            &[Permanent::new(CRYPTEX).counters(CounterKind::Unlock, 4)],
        )
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.can_activate(CRYPTEX, false),
        ]),
];

/// Kylox's Voltstrider collects evidence 6 with a sorcery and a creature card, attacks, and its
/// controller casts the sorcery among them, though it is no time to cast one.
const RIDES: [Action; 9] = [
    ME.activates(VOLTSTRIDER, 0),
    // Both cards are needed for 6, so neither is asked about.
    ME.has_cards(Zone::Exile, 2),
    Resolve,
    ME.creature(VOLTSTRIDER, true),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(VOLTSTRIDER),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, DIVINATION),
];

const fn rides(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[VOLTSTRIDER, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .graveyard(P0, &[DIVINATION, FLIER])
        .library(P0, &[names::PLAINS; 4])
}

/// "You may cast an instant or sorcery spell from among cards exiled with it. If that spell would
/// be put into a graveyard, put it on the bottom of its owner's library instead."
pub const EXILED_WITH: &[Scenario] = &[
    rides("Kylox's Voltstrider's spell goes to the bottom of its owner's library").actions(&[
        RIDES[0],
        RIDES[1],
        RIDES[2],
        RIDES[3],
        RIDES[4],
        RIDES[5],
        RIDES[6],
        RIDES[7],
        RIDES[8],
        ME.tapped(names::ISLAND, 3),
        Resolve,
        ME.has(Zone::Hand, names::PLAINS, 2),
        ME.has(Zone::Library, DIVINATION, 1),
        ME.library_top(&[names::PLAINS, names::PLAINS, DIVINATION]),
        ME.has(Zone::Exile, FLIER, 1),
    ]),
    rides("Kylox's Voltstrider's spell goes there when it is countered")
        .hand(P1, &[COUNTER])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            RIDES[0],
            RIDES[1],
            RIDES[2],
            RIDES[3],
            RIDES[4],
            RIDES[5],
            RIDES[6],
            RIDES[7],
            RIDES[8],
            // With no other response, both players pass on it.
            THEM.casts(COUNTER),
            ME.has(Zone::Hand, names::PLAINS, 0),
            ME.has(Zone::Library, DIVINATION, 1),
            ME.has(Zone::Graveyard, DIVINATION, 0),
        ]),
    Scenario::new("Kylox's Voltstrider that becomes a creature is still an enchantment")
        .interaction(&[names::ENCHANTED_EVENING, names::ERASE])
        .hand(P0, &[names::ERASE])
        .battlefield(P0, &[VOLTSTRIDER, names::ENCHANTED_EVENING, names::PLAINS])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.activates(VOLTSTRIDER, 0),
            Resolve,
            ME.creature(VOLTSTRIDER, true),
            ME.casts(names::ERASE),
            ME.targets(VOLTSTRIDER),
            Resolve,
            ME.has(Zone::Exile, VOLTSTRIDER, 1),
        ]),
    Scenario::new("Kylox's Voltstrider offers a creature card as its instant Adventure")
        .interaction(&[GIANT])
        .battlefield(P0, &[VOLTSTRIDER, names::MOUNTAIN, names::MOUNTAIN])
        .graveyard(P0, &[GIANT, FLIER])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            RIDES[0],
            RIDES[1],
            RIDES[2],
            RIDES[3],
            RIDES[4],
            RIDES[5],
            RIDES[6],
            RIDES[7],
            casts_offered(GIANT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
    // Eight lands pay for either face, so the face cast is the one offered.
    Scenario::new("Kylox's Voltstrider offers a modal double-faced card's sorcery face")
        .interaction(&[WEAVER])
        .battlefield(
            P0,
            &[
                VOLTSTRIDER,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[DJINN])
        .graveyard(P0, &[WEAVER, FLIER])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            RIDES[0],
            RIDES[1],
            RIDES[2],
            RIDES[3],
            RIDES[4],
            RIDES[5],
            RIDES[6],
            RIDES[7],
            casts_offered(WEAVER),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, DJINN),
            THEM.has(Zone::Battlefield, DJINN, 1),
            ME.has(Zone::Graveyard, VOLTSTRIDER, 1),
            ME.has(Zone::Library, WEAVER, 1),
        ]),
    // Three Plains pay for the creature face and not for the sorcery, so nothing is offered.
    Scenario::new("Kylox's Voltstrider does not offer a modal double-faced card's creature face")
        .interaction(&[WEAVER])
        .battlefield(
            P0,
            &[VOLTSTRIDER, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .graveyard(P0, &[WEAVER, FLIER])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            RIDES[0],
            RIDES[1],
            RIDES[2],
            RIDES[3],
            RIDES[4],
            RIDES[5],
            RIDES[6],
            RIDES[7],
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Exile, WEAVER, 1),
        ]),
];

/// Casts the back face of `card` when an effect offers it.
const fn casts_offered(card: &'static str) -> Action {
    ME.answers(
        DecisionKind::CastOffer,
        Pick::Cast {
            card,
            face: FaceIx::BACK,
            costs: Castings::NONE,
        },
    )
}

/// "It becomes a legendary creature named Mileva, the Stalwart ... and it gains "Other creatures
/// you control have indestructible.""
pub const NAMED: &[Scenario] = &[
    Scenario::new(
        "Tenth District Hero becomes Mileva, whose ability keeps others from destruction",
    )
    .interaction(&[DJINN, names::DOOM_BLADE])
    .hand(P0, &[names::DOOM_BLADE])
    .battlefield(
        P0,
        &[
            HERO,
            VANILLA,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .graveyard(P0, &[VANILLA, DJINN])
    .actions(&[
        ME.activates(HERO, 0),
        ME.picks_up_to(VANILLA),
        Resolve,
        ME.pt(HERO, 4, 4),
        ME.has_subtype(HERO, Subtype::Detective, true),
        ME.activates(HERO, 1),
        Resolve,
        ME.pt(HERO, 5, 5),
        ME.casts(names::DOOM_BLADE),
        ME.targets(VANILLA),
        Resolve,
        ME.controls(VANILLA, 1),
    ]),
    // The Needle stops abilities of a source named as the card is, and Mileva no longer is.
    Scenario::new("Pithing Needle naming Tenth District Hero does not stop Mileva")
        .interaction(&[DJINN, names::PITHING_NEEDLE])
        .hand(P0, &[names::PITHING_NEEDLE])
        .battlefield(
            P0,
            &[
                HERO,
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
        .graveyard(P0, &[DJINN, DJINN, DJINN])
        .actions(&[
            ME.activates(HERO, 0),
            // The Djinns are alike, so the first is taken without asking.
            ME.done_picking(),
            Resolve,
            ME.activates(HERO, 1),
            ME.done_picking(),
            Resolve,
            ME.casts(names::PITHING_NEEDLE),
            Resolve,
            ME.names(HERO),
            ME.can_activate(HERO, true),
        ]),
    // "Becomes a Human Detective" replaces the creature types it had (see CR 205.1a).
    Scenario::new("Tenth District Hero loses a creature type it was given before")
        .interaction(&[DJINN, names::LEYLINE_OF_TRANSFORMATION])
        .hand(P0, &[names::LEYLINE_OF_TRANSFORMATION])
        .battlefield(
            P0,
            &[
                HERO,
                VANILLA,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(names::LEYLINE_OF_TRANSFORMATION),
            Resolve,
            ME.chooses_named("Elk"),
            ME.has_subtype(HERO, Subtype::Elk, true),
            ME.activates(HERO, 0),
            Resolve,
            ME.has_subtype(HERO, Subtype::Elk, false),
            ME.has_subtype(HERO, Subtype::Human, true),
        ]),
    Scenario::new("Tenth District Hero that is no Detective stays what it is")
        .interaction(&[DJINN])
        .battlefield(P0, &[HERO, names::PLAINS, names::PLAINS, names::PLAINS])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.activates(HERO, 1),
            Resolve,
            ME.pt(HERO, 2, 3),
            ME.has(Zone::Exile, DJINN, 1),
        ]),
];
