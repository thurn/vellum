//! A permanent that becomes a copy of a card in exile that its ability chose or has just exiled:
//! Assimilation Aegis and Lazav, Familiar Stranger. Also casting cards that a counter or an
//! ability exiled: Kheru Spellsnatcher, Narset, Enlightened Master and Villainous Wealth.

use vellum_engine::card::FaceIx;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{Assertion, ME, Permanent, Resolve, THEM, advance_to};

use crate::{names, props};

const AEGIS: &str = names::ASSIMILATION_AEGIS;
const LAZAV: &str = names::LAZAV_FAMILIAR_STRANGER;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
/// 2/1.
const ELK: &str = props::VANILLA.card;
/// 2/2.
const BEAR: &str = props::GREEN_CREATURE.card;
/// 3/1 with flying.
const SPIRIT: &str = props::FLIER.card;
/// 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const REMOVAL: &str = props::REMOVAL.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// "Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains
/// attached to it, that creature becomes a copy of a creature card exiled with this Equipment."
/// The copy ends as the Equipment moves or leaves, and never begins if it has moved first
/// ([CR 611.2b]). The cards are those the first ability exiled ([CR 607.2a]).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
const WHILE_ATTACHED: &[Scenario] = &[
    Scenario::new("an equipped creature becomes a copy of the card its Equipment exiled")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.pt(SPIRIT, 3, 1),
        ]),
    Scenario::new("an Equipment that moves ends one copy and makes another")
        .hand(P0, &[AEGIS])
        .battlefield(
            P0,
            &[
                PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ELK, BEAR,
            ],
        )
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            ME.targets(ELK),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.activates(AEGIS, 2),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            ME.pt(ELK, 2, 1),
            ME.controls(BEAR, 0),
            ME.pt(SPIRIT, 3, 1),
        ]),
    Scenario::new("an Equipment that exiled nothing leaves its creature as it was")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.pt(ELK, 2, 1),
        ]),
    Scenario::new("an Equipment that leaves ends the copy and gives the card back")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[SPIRIT, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.passes(),
            THEM.casts(REMOVAL),
            THEM.targets(AEGIS),
            ME.pt(ELK, 2, 1),
            THEM.controls(SPIRIT, 1),
        ]),
    Scenario::new("an Equipment that left before its ability resolves copies nothing")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[SPIRIT, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            ME.passes(),
            THEM.casts(REMOVAL),
            THEM.targets(AEGIS),
            ME.pt(ELK, 2, 1),
        ]),
    // The ability that exiles is copied, so two cards are exiled with one Equipment.
    Scenario::new("its controller chooses which of two exiled cards the creature copies")
        .interaction(&[RESONATOR])
        .hand(P0, &[AEGIS])
        .battlefield(
            P0,
            &[
                PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, RESONATOR, ELK,
            ],
        )
        .battlefield(P1, &[SPIRIT, WOLF])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            ME.activates(RESONATOR, 0),
            Resolve,
            ME.targets(WOLF),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, SPIRIT, 1),
            THEM.has(Zone::Exile, WOLF, 1),
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.picks(WOLF),
            ME.controls(ELK, 0),
            ME.pt(WOLF, 3, 3),
        ]),
];

/// "Whenever you commit a crime, put a +1/+1 counter on Lazav. Then you may exile a card from a
/// graveyard. If a creature card was exiled this way, you may have Lazav become a copy of that card
/// until end of turn." Lazav keeps its counters as it becomes the copy, since copying
/// changes none ([CR 707.2]: "Other effects ..., status, counters, and stickers are not copied").
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
const JUST_EXILED: &[Scenario] = &[
    Scenario::new("a permanent becomes a copy of the card it exiled until end of turn")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[SPIRIT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.yes(),
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.controls(LAZAV, 0),
            ME.pt(SPIRIT, 4, 2),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a player may exile a creature card and copy nothing")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P0, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.has(Zone::Exile, SPIRIT, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a card of another kind is exiled and copied by nothing")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[PLAINS])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, PLAINS, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a player picks the card to exile among every graveyard")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P0, &[BEAR])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.picks(SPIRIT),
            ME.yes(),
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.has(Zone::Graveyard, BEAR, 1),
            ME.pt(SPIRIT, 4, 2),
            Resolve,
        ]),
    Scenario::new("a player may exile no card")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.no(),
            THEM.has(Zone::Graveyard, SPIRIT, 1),
            ME.counters(LAZAV, CounterKind::PlusOne, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("the card is exiled though what would copy it has left")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[ELK, ISLAND, ISLAND, ISLAND])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            THEM.casts(REMOVAL),
            THEM.targets(LAZAV),
            Resolve,
            ME.yes(),
            ME.picks(SPIRIT),
            ME.has(Zone::Hand, LAZAV, 1),
            THEM.has(Zone::Exile, SPIRIT, 1),
        ]),
];

const KHERU: &str = names::KHERU_SPELLSNATCHER;
const NARSET: &str = names::NARSET_ENLIGHTENED_MASTER;
const WEALTH: &str = names::VILLAINOUS_WEALTH;
const TYRANT: &str = names::CARNAGE_TYRANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPLINTERS: &str = names::BONE_SPLINTERS;
const GIANT: &str = names::BONECRUSHER_GIANT;
const SWEEPER: &str = names::RIFTSWEEPER;
const DIVINATION: &str = names::DIVINATION;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

/// Whether `player`'s priority offers casting `card` from exile.
const fn from_exile(player: Seat, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player,
        zone: Zone::Exile,
        card,
        available,
    })
}

const TURN_UP: Action = Action::TurnFaceUp {
    player: P0,
    card: KHERU,
};

/// "If that spell is countered this way, exile it instead ... You may cast that card without
/// paying its mana cost for as long as it remains exiled."
const COUNTERED_AND_CAST: &[Scenario] = &[
    Scenario::new("a countered creature spell is cast from exile on a later turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(KHERU).face_down()])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEAR])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            THEM.casts(BEAR),
            TURN_UP,
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.face_down(KHERU, 0),
            THEM.has(Zone::Exile, BEAR, 1),
            advance_to(3, TurnStep::PrecombatMain),
            from_exile(P0, BEAR, true),
            ME.casts(BEAR),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
    Scenario::new("a spell that can't be countered gives no permission")
        .interaction(&[TYRANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(KHERU).face_down()])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[TYRANT])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            THEM.casts(TYRANT),
            TURN_UP,
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            THEM.controls(TYRANT, 1),
            THEM.has(Zone::Exile, TYRANT, 0),
        ]),
    Scenario::new("a countered card that has left exile can't be cast")
        .interaction(&[SWEEPER])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(KHERU).face_down()])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[SWEEPER])
        .hand(P1, &[BEAR])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            THEM.casts(BEAR),
            TURN_UP,
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(SWEEPER),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEAR, 0),
            from_exile(P0, BEAR, false),
        ]),
];

/// "Until end of turn, you may cast noncreature spells from among those cards without paying
/// their mana costs."
const NONCREATURE_FREE: &[Scenario] = &[
    Scenario::new("only noncreature spells are cast, at their usual times, until end of turn")
        .interaction(&[BOLT, DIVINATION])
        .battlefield(P0, &[NARSET])
        .library(
            P0,
            &[BOLT, ELK, DIVINATION, ISLAND, BOLT, ISLAND, ISLAND, ISLAND],
        )
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.attacks_with(NARSET),
            Resolve,
            from_exile(P0, BOLT, true),
            from_exile(P0, ELK, false),
            from_exile(P0, ISLAND, false),
            from_exile(P0, DIVINATION, false),
            advance_to(1, TurnStep::PostcombatMain),
            from_exile(P0, DIVINATION, true),
            ME.casts(DIVINATION),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            from_exile(P0, BOLT, false),
        ]),
    Scenario::new("the instant Adventure of an exiled creature card is a noncreature spell")
        .interaction(&[GIANT])
        .battlefield(P0, &[NARSET])
        .library(P0, &[GIANT, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.attacks_with(NARSET),
            Resolve,
            ME.casts_face(GIANT, FaceIx::BACK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
];

/// "Target opponent exiles the top X cards of their library. You may cast any number of spells
/// with mana value X or less from among them without paying their mana costs."
const WEALTH_CASTS: &[Scenario] = &[
    Scenario::new("an X of 0 exiles nothing")
        .interaction(&[BOLT])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND])
        .hand(P0, &[WEALTH])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            ME.casts(WEALTH),
            Resolve,
            THEM.has(Zone::Exile, BOLT, 0),
            ME.has(Zone::Graveyard, WEALTH, 1),
        ]),
    Scenario::new("spells of mana value X or less are cast, and one of more is not offered")
        .interaction(&[BOLT, TYRANT])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WEALTH])
        .library(P1, &[BOLT, TYRANT, ISLAND])
        .actions(&[
            ME.casts(WEALTH),
            ME.x(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Exile, TYRANT, 1),
            from_exile(P0, TYRANT, false),
        ]),
    Scenario::new("cards its controller declines stay exiled and can't be cast later")
        .interaction(&[BOLT])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WEALTH])
        .library(P1, &[BOLT, BEAR, ISLAND])
        .actions(&[
            ME.casts(WEALTH),
            ME.x(2),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Exile, BOLT, 1),
            THEM.has(Zone::Exile, BEAR, 1),
            advance_to(3, TurnStep::PostcombatMain),
            from_exile(P0, BOLT, false),
        ]),
    Scenario::new("a spell cast this way still needs its sacrifice")
        .interaction(&[SPLINTERS])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, ELK])
        .battlefield(P1, &[BEAR])
        .hand(P0, &[WEALTH])
        .library(P1, &[SPLINTERS, ISLAND])
        .actions(&[
            ME.casts(WEALTH),
            ME.x(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SPLINTERS),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, ELK, 1),
            THEM.has(Zone::Graveyard, BEAR, 1),
        ]),
    Scenario::new("a spell whose sacrifice can't be paid is not offered")
        .interaction(&[SPLINTERS])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR])
        .hand(P0, &[WEALTH])
        .library(P1, &[SPLINTERS, ISLAND])
        .actions(&[
            ME.casts(WEALTH),
            ME.x(1),
            Resolve,
            THEM.has(Zone::Exile, SPLINTERS, 1),
            THEM.controls(BEAR, 1),
            ME.has(Zone::Graveyard, WEALTH, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AEGIS, WHILE_ATTACHED),
    (LAZAV, JUST_EXILED),
    (KHERU, COUNTERED_AND_CAST),
    (NARSET, NONCREATURE_FREE),
    (WEALTH, WEALTH_CASTS),
];
