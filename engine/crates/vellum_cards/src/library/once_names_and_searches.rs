//! A cast of an instant or sorcery from the top of a library once each turn ([CR 601.3]), a
//! search for the cards with an exiled permanent's name in its controller's zones
//! ([CR 701.23a]), and a resolved effect that renames a permanent and replaces its abilities
//! ([CR 612.8], [CR 613.1f]).
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 701.23a]: https://yawgatog.com/resources/magic-rules/#R70123a
//! [CR 612.8]: https://yawgatog.com/resources/magic-rules/#R6128
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f

use vellum_card::{FaceIx, Subtype, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const JOHANN: &str = names::JOHANN_APPRENTICE_SORCERER;
const END: &str = names::THE_END;
const WITNESS: &str = names::WITNESS_PROTECTION;
const CRAG: &str = names::THE_IRENCRAG;
const TEZZERET: &str = names::TEZZERET_BETRAYER_OF_FLESH;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const HUNTER: &str = names::GINGERBREAD_HUNTER;
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

const fn may_cast(player: Player, card: &'static str, zone: Zone, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone,
        card,
        available,
    })
}

/// "Once each turn, you may cast an instant or sorcery spell from the top of your library."
const INSTANT_OR_SORCERY_FROM_THE_TOP: &[Scenario] = &[
    // The instant in hand keeps the player's priority a decision.
    Scenario::new("Johann casts one instant from the top each turn")
        .interaction(&[BOLT, names::SHOCK])
        .battlefield(P0, &[JOHANN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::SHOCK])
        .library(P0, &[BOLT, BOLT, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            may_cast(ME, BOLT, Zone::Library, false),
        ]),
    Scenario::new("Johann casts a sorcery from the top")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[JOHANN, ISLAND, ISLAND, ISLAND])
        .library(P0, &[DIVINATION, ISLAND, PLAINS])
        .actions(&[ME.casts(DIVINATION), Resolve, ME.has_cards(Zone::Hand, 2)]),
    Scenario::new("Johann casts no creature spell from the top")
        .interaction(&[BOLT])
        .battlefield(P0, &[JOHANN, names::FOREST, names::FOREST, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[may_cast(ME, BEARS, Zone::Library, false)]),
    Scenario::new("Johann casts the instant Adventure of a creature card on top")
        .interaction(&[HUNTER])
        .battlefield(P0, &[JOHANN, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .library(P0, &[HUNTER, ISLAND])
        .actions(&[
            ME.casts_face(HUNTER, FaceIx::BACK),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, HUNTER, 1),
        ]),
];

/// "Search its controller's graveyard, hand, and library for any number of cards with the same
/// name as that permanent and exile them. That player shuffles, then draws a card for each
/// card exiled from their hand this way."
const SEARCH_FOR_ITS_NAME: &[Scenario] = &[
    Scenario::new("The End takes every copy and replaces the ones from the hand")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[END])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[BEARS])
        .library(P1, &[BEARS, ISLAND, PLAINS])
        .actions(&[
            ME.casts(END),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            THEM.has(Zone::Exile, BEARS, 4),
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Library, BEARS, 0),
            // One card for the Bears from their hand, and the draw of their own turn, which
            // has begun by now since neither player had anything to do.
            THEM.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Library, 0),
        ]),
    Scenario::new("The End draws nothing for a card that was not in the hand")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[END])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[])
        .library(P1, &[ISLAND, PLAINS])
        .actions(&[
            ME.casts(END),
            Resolve,
            ME.picks_up_to(BEARS),
            THEM.has(Zone::Exile, BEARS, 2),
            // Only the draw of their own turn.
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("The End searches the controller of a stolen creature, not its owner")
        .interaction(&[names::CONTROL_MAGIC])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .hand(P0, &[END])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[names::CONTROL_MAGIC])
        .graveyard(P1, &[BEARS])
        .at(2, P1, vellum_card::TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(names::CONTROL_MAGIC),
            Resolve,
            THEM.passes(),
            ME.casts(END),
            Resolve,
            ME.picks_up_to(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // See CR 612.8: "That object loses any names it had and has only the specified name." No card
    // in the zones is a Legitimate Businessperson, so the search finds nothing to pick.
    Scenario::new("The End takes no card with the name a renamed creature had lost")
        .interaction(&[WITNESS])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, ISLAND])
        .hand(P0, &[END, WITNESS])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[BEARS])
        .library(P1, &[BEARS, ISLAND, PLAINS, ISLAND])
        .actions(&[
            ME.casts(WITNESS),
            Resolve,
            ME.casts(END),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Library, BEARS, 1),
        ]),
    Scenario::new("The End costs {2} less at 5 life")
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[END])
        .life(P0, 5)
        .battlefield(P1, &[BEARS])
        .actions(&[ME.casts(END), Resolve, THEM.has(Zone::Exile, BEARS, 1)]),
    Scenario::new("The End is not cheaper at 6 life")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[END])
        .life(P0, 6)
        .battlefield(P1, &[BEARS])
        .actions(&[ME.casts(END), ME.tapped(SWAMP, 4), Resolve]),
    Scenario::new("The End does nothing when its target has left")
        .interaction(&[BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[END, BOLT])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.casts(END),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 2),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
];

/// "You may have The Irencrag become a legendary Equipment artifact named Everflame, Heroes'
/// Legacy. If you do, it gains equip {3} and "Equipped creature gets +3/+3" and loses all
/// other abilities."
const RENAMED_AND_EQUIPPING: &[Scenario] = &[
    Scenario::new("The Irencrag becomes Everflame and equips the legendary creature")
        .interaction(&[LEGEND])
        .battlefield(P0, &[CRAG, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LEGEND])
        .actions(&[
            ME.casts(LEGEND),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has_subtype(CRAG, Subtype::Equipment, true),
            ME.activates_granted(CRAG, 0),
            Resolve,
            ME.pt(LEGEND, 5, 5),
        ]),
    // Isamaru costs one Plains, so the remaining two cannot pay for equip on their own.
    // Swords keeps priority available even when the equip ability is absent.
    Scenario::new("Everflame no longer taps for mana")
        .interaction(&[LEGEND, SWORDS])
        .battlefield(P0, &[CRAG, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LEGEND, SWORDS])
        .actions(&[
            ME.casts(LEGEND),
            Resolve,
            Resolve,
            ME.yes(),
            ME.can_activate(CRAG, false),
        ]),
    Scenario::new("Everflame and an unrenamed Irencrag can coexist")
        .interaction(&[LEGEND])
        .battlefield(P0, &[CRAG, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LEGEND, CRAG])
        .actions(&[
            ME.casts(LEGEND),
            Resolve,
            Resolve,
            ME.yes(),
            ME.casts(CRAG),
            Resolve,
            ME.controls(CRAG, 2),
        ]),
    Scenario::new("Everflame stops being a creature after an earlier animation")
        .interaction(&[TEZZERET, LEGEND])
        .battlefield(P0, &[CRAG, TEZZERET, PLAINS])
        .hand(P0, &[LEGEND])
        .actions(&[
            ME.activates(TEZZERET, 2),
            Resolve,
            ME.creature(CRAG, true),
            ME.casts(LEGEND),
            Resolve,
            Resolve,
            ME.yes(),
            ME.creature(CRAG, false),
        ]),
    Scenario::new("The Irencrag stays as it is when its controller declines")
        .interaction(&[LEGEND])
        .battlefield(P0, &[CRAG, PLAINS])
        .hand(P0, &[LEGEND])
        .actions(&[
            ME.casts(LEGEND),
            Resolve,
            Resolve,
            ME.no(),
            ME.pt(LEGEND, 2, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JOHANN, INSTANT_OR_SORCERY_FROM_THE_TOP),
    (END, SEARCH_FOR_ITS_NAME),
    (CRAG, RENAMED_AND_EQUIPPING),
];
