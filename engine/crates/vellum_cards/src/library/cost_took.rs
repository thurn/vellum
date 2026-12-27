//! What a spell's additional cost chose or discarded, which its effect reads
//! ([`vellum_card::Objects::Paid`]): the power of a creature chosen or of a card revealed in hand,
//! and whether the card discarded was a land card. And how many cards an activated ability's cost
//! exiled from a graveyard.
//!
//! [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h): "if it's no longer in that
//! zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the
//! object's last known information."

use vellum_card::{Colors, Subtype};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const EMERGENCE: &str = names::MONSTROUS_EMERGENCE;
const PRIZE: &str = names::GRAB_THE_PRIZE;
const DRAGON: &str = names::SHIVAN_DRAGON;
const GIANT: &str = names::HILL_GIANT;
const WURM: &str = names::CRAW_WURM;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const PEACE: &str = names::REST_IN_PEACE;
const FORK: &str = names::FORK;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const WEFT: &str = names::CORPSEWEFT;
const NATURALIZE: &str = names::NATURALIZE;
const DISFIGURE: &str = names::DISFIGURE;
const HORROR: &str = "Zombie Horror Token";

/// "As an additional cost to cast this spell, choose a creature you control or reveal a creature
/// card from your hand." The spell deals damage equal to that one's power.
pub const CHOSEN_OR_REVEALED: &[Scenario] = &[
    // Craw Wurm is a 6/4, which the 3/3 Hill Giant would not kill.
    Scenario::new("a creature card revealed from hand deals damage equal to its power")
        .interaction(&[DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[WURM])
        .hand(P0, &[EMERGENCE, DRAGON])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(DRAGON),
            ME.has(Zone::Hand, DRAGON, 1),
            Resolve,
            THEM.controls(WURM, 0),
            ME.has(Zone::Hand, DRAGON, 1),
        ]),
    Scenario::new("a creature chosen on the battlefield deals damage equal to its power")
        .interaction(&[DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[BEARS, WURM])
        .hand(P0, &[EMERGENCE, DRAGON])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(GIANT),
            Resolve,
            THEM.controls(WURM, 1),
            ME.controls(GIANT, 1),
            ME.tapped(GIANT, 0),
        ]),
    Scenario::new("a chosen creature that has died has the power it last had")
        .interaction(&[BOLT, DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P0, &[EMERGENCE, DRAGON])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(BEARS),
            ME.picks(GIANT),
            THEM.casts(BOLT),
            THEM.targets(GIANT),
            // Once Lightning Bolt has resolved nobody can respond, so the spell resolves too.
            Resolve,
            ME.controls(GIANT, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("a revealed card that has left the hand has the power it had there")
        .interaction(&[THRILL, DRAGON])
        .battlefield(P0, &[GIANT, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WURM])
        .hand(P0, &[EMERGENCE, THRILL, DRAGON, ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(WURM),
            ME.picks(DRAGON),
            ME.casts(THRILL),
            ME.picks(DRAGON),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 1),
            Resolve,
            THEM.controls(WURM, 0),
        ]),
];

/// "If the discarded card wasn't a land card, [this spell] deals 2 damage to each opponent."
pub const DISCARDED_KIND: &[Scenario] = &[
    Scenario::new("a nonland card discarded as a cost has the spell deal damage")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(BEARS),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new("a land card discarded as a cost has the spell deal no damage")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(FOREST),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            THEM.life(20),
        ]),
    Scenario::new("a land card that is exiled as it is discarded is still a land card")
        .interaction(&[PEACE])
        .battlefield(P0, &[PEACE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PRIZE, BEARS, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(FOREST),
            ME.has(Zone::Exile, FOREST, 1),
            Resolve,
            THEM.life(20),
        ]),
    // "A copy of a spell ... copies ... decisions made" for it, the cost paid among them: the copy
    // reads the same discarded card (see CR 707.10).
    Scenario::new("a copy of the spell reads the card that was discarded for the original")
        .interaction(&[FORK])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[PRIZE, FORK, BEARS])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(PRIZE),
            ME.picks(BEARS),
            ME.casts(FORK),
            Resolve,
            Resolve,
            THEM.life(18),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Hand, ISLAND, 4),
        ]),
];

/// "Exile one or more creature cards from your graveyard: Create a tapped X/X ... token, where X is
/// twice the number of cards exiled this way."
pub const EXILED_COUNT: &[Scenario] = &[
    // The opponent's creature card and the player's own noncreature card can't pay. The Lightning
    // Bolt in hand gives the player priority with something else to do.
    Scenario::new("with no creature card in its player's graveyard the cost can't be paid")
        .interaction(&[BOLT])
        .battlefield(P0, &[WEFT, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[BOLT])
        .graveyard(P1, &[BEARS])
        .actions(&[ME.can_activate(WEFT, false)]),
    Scenario::new("one creature card exiled makes a tapped 2/2")
        .interaction(&[BOLT])
        .battlefield(P0, &[WEFT, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, BOLT])
        .graveyard(P1, &[GIANT])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
            Resolve,
            ME.controls(HORROR, 1),
            ME.token_pt(HORROR, 2, 2),
            ME.tapped(HORROR, 1),
            ME.colored(Zone::Battlefield, HORROR, Colors::BLACK),
            ME.has_subtype(HORROR, Subtype::Zombie, true),
            ME.has_subtype(HORROR, Subtype::Horror, true),
        ]),
    Scenario::new("the player may stop at one of three creature cards")
        .battlefield(P0, &[WEFT, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, GIANT, WURM])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.picks(GIANT),
            ME.done_picking(),
            ME.has(Zone::Exile, GIANT, 1),
            ME.has_cards(Zone::Graveyard, 2),
            Resolve,
            ME.token_pt(HORROR, 2, 2),
        ]),
    // The cards are taken from the bottom of the graveyard up, and it lists its top card first.
    Scenario::new("three creature cards exiled make a 6/6")
        .battlefield(P0, &[WEFT, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, GIANT, WURM])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.picks(WURM),
            ME.picks_up_to(GIANT),
            ME.picks_up_to(BEARS),
            ME.has_cards(Zone::Exile, 3),
            ME.has_cards(Zone::Graveyard, 0),
            Resolve,
            ME.token_pt(HORROR, 6, 6),
        ]),
    Scenario::new("the cards exiled still count once the permanent is destroyed in response")
        .interaction(&[NATURALIZE])
        .battlefield(P0, &[WEFT, SWAMP, SWAMP])
        .battlefield(P1, &[FOREST, FOREST])
        .graveyard(P0, &[BEARS, GIANT])
        .hand(P1, &[NATURALIZE])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.picks(GIANT),
            ME.picks_up_to(BEARS),
            // Corpseweft is the only legal target.
            THEM.casts(NATURALIZE),
            // Once Naturalize has resolved nobody can respond, so the ability resolves too.
            Resolve,
            ME.controls(WEFT, 0),
            ME.token_pt(HORROR, 4, 4),
        ]),
    Scenario::new("a token keeps its size after a second activation")
        .battlefield(P0, &[WEFT, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, GIANT, WURM])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.picks(WURM),
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            Resolve,
            ME.token_pt(HORROR, 4, 4),
            ME.activates(WEFT, 0),
            Resolve,
            ME.controls(HORROR, 2),
            ME.token_pt(HORROR, 4, 4),
        ]),
    Scenario::new("a later activation counts none of the cards exiled before")
        .interaction(&[DISFIGURE])
        .battlefield(P0, &[WEFT, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, GIANT, WURM])
        .hand(P0, &[DISFIGURE])
        .actions(&[
            ME.activates(WEFT, 0),
            ME.picks(WURM),
            ME.done_picking(),
            Resolve,
            ME.token_pt(HORROR, 2, 2),
            // The token is the only creature to target.
            ME.casts(DISFIGURE),
            Resolve,
            ME.controls(HORROR, 0),
            ME.activates(WEFT, 0),
            ME.picks(GIANT),
            ME.picks_up_to(BEARS),
            Resolve,
            ME.token_pt(HORROR, 4, 4),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EMERGENCE, CHOSEN_OR_REVEALED),
    (PRIZE, DISCARDED_KIND),
    (WEFT, EXILED_COUNT),
];
