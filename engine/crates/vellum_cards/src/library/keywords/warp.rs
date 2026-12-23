//! Warp that a rule change gives cards in a hand, warp from a graveyard, warped cards in exile,
//! and the questions other cards ask about warp ([CR 702.185a], [CR 702.185b]).
//!
//! [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
//! [CR 702.185b]: https://yawgatog.com/resources/magic-rules/#R702185b

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const TANNUK: &str = names::TANNUK_STEADFAST_SECOND;
const CULLER: &str = names::TIMELINE_CULLER;
const ENCOUNTER: &str = names::CLOSE_ENCOUNTER;
const BLADE: &str = names::BLADE_OF_THE_SWARM;
const BORE: &str = names::FULL_BORE;
const GIANT: &str = names::HILL_GIANT;
const COLOSSUS: &str = names::BYGONE_COLOSSUS;
const WURM: &str = names::GERMINATING_WURM;
const BEARS: &str = names::GRIZZLY_BEARS;
const MURDER: &str = names::MURDER;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

/// Player 0 casts `card` paying `costs`.
const fn cast(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Player 0 casts `card` for the warp cost it prints.
const fn warps(card: &'static str) -> Action {
    cast(card, Castings::only(0))
}

/// The cast for the warp cost a rule change gives.
const GIVEN: Castings = Castings::NONE.with_keyed(1);

/// Whether player 0 may cast `card` from `zone` now.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// Tannuk's "Artifact cards and red creature cards in your hand have warp {2}{R}."
pub const GIVEN_IN_HAND: &[Scenario] = &[
    // Hill Giant's mana cost is {3}{R}, which three lands can't pay. Tannuk gives it haste too.
    Scenario::new("a red creature card is cast for the warp Tannuk gives it and exiled")
        .interaction(&[GIANT])
        .battlefield(P0, &[TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            cast(GIANT, GIVEN),
            Resolve,
            ME.controls(GIANT, 1),
            ME.tapped(MOUNTAIN, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.life(17),
            Resolve,
            ME.controls(GIANT, 0),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    Scenario::new("a card exiled by the warp Tannuk gave it is cast from exile on a later turn")
        .interaction(&[GIANT])
        .battlefield(P0, &[TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .library(P0, &[SWAMP; 4])
        .library(P1, &[SWAMP; 4])
        .actions(&[
            cast(GIANT, GIVEN),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, GIANT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(GIANT),
            Resolve,
            ME.tapped(MOUNTAIN, 4),
            ME.controls(GIANT, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            ME.controls(GIANT, 1),
        ]),
    // The spell was cast for its warp cost, so the ability is the spell's own.
    Scenario::new("a card given warp is exiled after Tannuk has left before it resolves")
        .interaction(&[GIANT, MURDER])
        .battlefield(P0, &[TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            cast(GIANT, GIVEN),
            THEM.casts(MURDER),
            Resolve,
            ME.controls(TANNUK, 0),
            ME.controls(GIANT, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(GIANT, 0),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    Scenario::new("a card that prints warp may be cast for the warp Tannuk gives it")
        .interaction(&[COLOSSUS])
        .battlefield(P0, &[TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[COLOSSUS])
        .actions(&[
            cast(COLOSSUS, GIVEN),
            Resolve,
            ME.controls(COLOSSUS, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, COLOSSUS, 1),
        ]),
    Scenario::new("a card that prints warp may still be cast for it beside Tannuk")
        .interaction(&[COLOSSUS])
        .battlefield(P0, &[TANNUK, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[COLOSSUS])
        .actions(&[warps(COLOSSUS), Resolve, ME.controls(COLOSSUS, 1)]),
    // Four Mountains cast neither a white creature with no warp nor a land.
    Scenario::new("Tannuk gives warp to no card that is neither an artifact nor a red creature")
        .interaction(&[names::SAVANNAH_LIONS, names::LIGHTNING_BOLT])
        .battlefield(P0, &[TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::SAVANNAH_LIONS, names::LIGHTNING_BOLT])
        .actions(&[castable(Zone::Hand, names::SAVANNAH_LIONS, false)]),
];

/// Timeline Culler's "You may cast this card from your graveyard using its warp ability."
pub const FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Timeline Culler is cast from the graveyard for its warp cost and exiled")
        .battlefield(P0, &[SWAMP])
        .graveyard(P0, &[CULLER])
        .actions(&[
            warps(CULLER),
            ME.life(18),
            Resolve,
            ME.controls(CULLER, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(CULLER, 0),
            ME.has(Zone::Exile, CULLER, 1),
        ]),
    Scenario::new("Timeline Culler is cast from the hand for its warp cost")
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[CULLER])
        .actions(&[warps(CULLER), ME.life(18), Resolve, ME.controls(CULLER, 1)]),
    // One life can't pay two, and two Swamps would pay the mana cost {B}{B}.
    Scenario::new("Timeline Culler is not cast from the graveyard for its mana cost")
        .interaction(&[names::DARK_RITUAL])
        .life(P0, 1)
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[names::DARK_RITUAL])
        .graveyard(P0, &[CULLER])
        .actions(&[castable(Zone::Graveyard, CULLER, false)]),
];

/// Close Encounter's "choose a creature you control or a warped creature card you own in exile".
pub const CHOSEN: &[Scenario] = &[
    // Hill Giant's 3 power kills a creature with toughness 3, and the Bears' 2 would not.
    Scenario::new("Close Encounter deals the power of the creature its caster chose")
        .interaction(&[GIANT, names::CENTAUR_COURSER])
        .battlefield(P0, &[BEARS, GIANT, FOREST, FOREST])
        .battlefield(P1, &[names::CENTAUR_COURSER])
        .hand(P0, &[ENCOUNTER])
        .actions(&[
            ME.casts(ENCOUNTER),
            ME.targets(names::CENTAUR_COURSER),
            ME.picks(GIANT),
            Resolve,
            THEM.controls(names::CENTAUR_COURSER, 0),
            ME.controls(GIANT, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Close Encounter deals the power of a warped card in exile")
        .interaction(&[COLOSSUS, WURM])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .battlefield(P1, &[WURM])
        .hand(P0, &[COLOSSUS, ENCOUNTER])
        .actions(&[
            warps(COLOSSUS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, COLOSSUS, 1),
            ME.casts(ENCOUNTER),
            Resolve,
            THEM.controls(WURM, 0),
            ME.has(Zone::Exile, COLOSSUS, 1),
        ]),
    // Of the creature and the two warped cards, Leonin Scimitar is no creature card.
    Scenario::new("Close Encounter offers a creature and a warped creature card together")
        .interaction(&[TANNUK, COLOSSUS, WURM])
        .battlefield(
            P0,
            &[
                TANNUK, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[WURM])
        .hand(P0, &[COLOSSUS, names::LEONIN_SCIMITAR, ENCOUNTER])
        .actions(&[
            cast(names::LEONIN_SCIMITAR, GIVEN),
            Resolve,
            cast(COLOSSUS, GIVEN),
            Resolve,
            ME.passes(),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, COLOSSUS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, COLOSSUS, 1),
            ME.has(Zone::Exile, names::LEONIN_SCIMITAR, 1),
            ME.casts(ENCOUNTER),
            ME.targets(WURM),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(COLOSSUS),
            Resolve,
            THEM.controls(WURM, 0),
            ME.controls(TANNUK, 1),
        ]),
    // A card in exile that no warp put there is not warped, though it has warp.
    Scenario::new("Close Encounter can't be cast with nothing to choose")
        .interaction(&[COLOSSUS, WURM, names::LLANOWAR_ELVES])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[WURM])
        .hand(P0, &[ENCOUNTER, names::LLANOWAR_ELVES])
        .exile(P0, &[COLOSSUS])
        .actions(&[castable(Zone::Hand, ENCOUNTER, false)]),
    // The ruling: "If that creature is no longer on the battlefield when Close Encounter
    // resolves, use that creature's power as it last existed on the battlefield".
    Scenario::new("Close Encounter deals the last power of a chosen creature that left")
        .interaction(&[GIANT, MURDER])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ENCOUNTER])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(ENCOUNTER),
            ME.targets(BEARS),
            THEM.casts(MURDER),
            THEM.targets(GIANT),
            Resolve,
            ME.controls(GIANT, 0),
            THEM.controls(BEARS, 0),
        ]),
];

/// Blade of the Swarm's "Put target exiled card with warp on the bottom of its owner's library."
pub const EXILED_WITH_WARP: &[Scenario] = &[
    // The ruling: "can target any card in exile that has the warp ability, not just one that was
    // exiled due to the delayed triggered ability created by a warp ability."
    Scenario::new("Blade of the Swarm puts an opponent's exiled card with warp into their library")
        .interaction(&[COLOSSUS])
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[BLADE])
        .exile(P1, &[COLOSSUS, BEARS])
        .actions(&[
            ME.casts(BLADE),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            THEM.has(Zone::Exile, COLOSSUS, 0),
            THEM.has(Zone::Library, COLOSSUS, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.counters(BLADE, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Blade of the Swarm gets counters where no exiled card has warp")
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[BLADE])
        .exile(P1, &[BEARS])
        .actions(&[
            ME.casts(BLADE),
            Resolve,
            Resolve,
            ME.counters(BLADE, CounterKind::PlusOne, 2),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];

/// Full Bore's "If that creature was cast for its warp cost, it also gains trample and haste".
pub const WAS_WARPED: &[Scenario] = &[
    Scenario::new("Full Bore gives a creature cast for its warp cost trample and haste")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[WURM, BORE])
        .actions(&[
            warps(WURM),
            Resolve,
            Resolve,
            ME.casts(BORE),
            Resolve,
            ME.pt(WURM, 8, 7),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WURM),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(BEARS, 0),
            THEM.life(14),
        ]),
    Scenario::new("Full Bore gives only the bonus to a creature cast for its mana cost")
        .interaction(&[WURM])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[WURM, BORE])
        .actions(&[
            ME.casts(WURM),
            Resolve,
            Resolve,
            ME.casts(BORE),
            Resolve,
            ME.pt(WURM, 8, 7),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TANNUK, GIVEN_IN_HAND),
    (CULLER, FROM_GRAVEYARD),
    (ENCOUNTER, CHOSEN),
    (BLADE, EXILED_WITH_WARP),
    (BORE, WAS_WARPED),
];
