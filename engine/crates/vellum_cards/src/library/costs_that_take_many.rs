//! Effects that read everything a cost took: how many creatures were sacrificed with their source,
//! the total mana value of the cards discarded, and the mana value of a sacrificed creature
//! ([CR 601.2h]): "The player pays the total cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, stack};

use crate::{names, props};

const EVANGEL: &str = names::EMRAKULS_EVANGEL;
const WRATH: &str = names::NAHIRIS_WRATH;
const EVOLUTION: &str = names::ELDRITCH_EVOLUTION;
const HORROR: &str = "Eldrazi Horror Token";
/// A creature that is an Eldrazi.
const MIMIC: &str = names::ELDRAZI_MIMIC;
const ARTIST: &str = names::BLOOD_ARTIST;
const ANGEL: &str = names::SERRA_ANGEL;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
/// A card with {X} in its mana cost, whose mana value is 2 anywhere but on the stack.
const TWILIGHT: &str = names::RED_SUNS_TWILIGHT;
/// A card with mana value 3 and madness.
const TEMPER: &str = names::FIERY_TEMPER;
const TWINCAST: &str = names::TWINCAST;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const ISLAND: &str = names::ISLAND;
const GIANT: &str = names::HILL_GIANT;
const LIONS: &str = names::SAVANNAH_LIONS;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// "Sacrifice this creature and any number of other non-Eldrazi creatures" ([CR 701.21a]): "To
/// sacrifice a permanent, its controller moves it from the battlefield directly to its owner's
/// graveyard." The ability counts its own source once, and all of them leave together.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
const SACRIFICED_WITH_THIS: &[Scenario] = &[
    Scenario::new("Emrakul's Evangel sacrificed alone makes one Eldrazi Horror")
        .battlefield(P0, &[EVANGEL, BEARS])
        .actions(&[
            ME.activates(EVANGEL, 0),
            ME.done_picking(),
            ME.has(Zone::Graveyard, EVANGEL, 1),
            Resolve,
            ME.controls(HORROR, 1),
            ME.token_pt(HORROR, 3, 2),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Emrakul's Evangel asks nothing where there is only an Eldrazi to sacrifice")
        .interaction(&[MIMIC])
        .battlefield(P0, &[EVANGEL, MIMIC])
        .actions(&[
            ME.activates(EVANGEL, 0),
            ME.has(Zone::Graveyard, EVANGEL, 1),
            ME.controls(MIMIC, 1),
            Resolve,
            ME.controls(HORROR, 1),
        ]),
    Scenario::new("Emrakul's Evangel makes an Eldrazi Horror for each creature and for itself")
        .battlefield(P0, &[EVANGEL, BEARS, GIANT, LIONS])
        .actions(&[
            ME.activates(EVANGEL, 0),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            ME.has_cards(Zone::Graveyard, 3),
            Resolve,
            ME.controls(HORROR, 3),
            ME.controls(LIONS, 1),
        ]),
    Scenario::new("A creature sacrificed with Emrakul's Evangel sees it die")
        .interaction(&[ARTIST])
        .battlefield(P0, &[EVANGEL, ARTIST])
        .actions(&[
            ME.activates(EVANGEL, 0),
            ME.picks_up_to(ARTIST),
            Action::order_trigger(P0, ARTIST, 0),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            THEM.life(18),
            Resolve,
            ME.controls(HORROR, 2),
        ]),
];

/// "Damage equal to the total mana value of the discarded cards to each of up to X target creatures
/// and/or planeswalkers" ([CR 601.2b]): "If the spell has a variable cost that will be paid as it's
/// being cast (such as an {X} in its mana cost; see rule 107.3), the player announces the value of
/// that variable." X is the number of cards, and the damage is what they are worth.
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
const DISCARDED_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Nahiri's Wrath deals the total to each target and does not divide it")
        .interaction(&[ANGEL, ELEMENTAL])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[WRATH, GIANT, SWAMP, LIONS])
        .battlefield(P1, &[ANGEL, ELEMENTAL])
        .actions(&[
            ME.casts(WRATH),
            ME.x(2),
            ME.target_count(2),
            ME.targets(ANGEL),
            ME.picks(GIANT),
            ME.picks(SWAMP),
            ME.has(Zone::Hand, LIONS, 1),
            Resolve,
            THEM.controls(ANGEL, 0),
            THEM.controls(ELEMENTAL, 0),
        ]),
    Scenario::new("Nahiri's Wrath counts the {X} of a discarded card as 0")
        .interaction(&[TWILIGHT, ANGEL])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[WRATH, TWILIGHT, LIONS, SWAMP])
        .battlefield(P1, &[ANGEL, GIANT])
        .actions(&[
            ME.casts(WRATH),
            ME.x(2),
            ME.target_count(2),
            ME.targets(ANGEL),
            ME.picks(TWILIGHT),
            ME.picks(LIONS),
            Resolve,
            THEM.controls(ANGEL, 1),
            THEM.controls(GIANT, 0),
        ]),
    Scenario::new("Nahiri's Wrath with X of 0 discards nothing and has no target")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[WRATH, GIANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(WRATH),
            ME.x(0),
            ME.has(Zone::Hand, GIANT, 1),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.has(Zone::Graveyard, WRATH, 1),
        ]),
    Scenario::new("Nahiri's Wrath may have fewer targets than X, and one of them may leave")
        .interaction(&[BOLT, ANGEL, ELEMENTAL])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[WRATH, GIANT, SWAMP, FOREST])
        .battlefield(P1, &[ANGEL, ELEMENTAL, BEARS, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(WRATH),
            ME.x(3),
            ME.target_count(2),
            ME.targets(ANGEL),
            ME.targets(BEARS),
            ME.picks(GIANT),
            ME.picks(SWAMP),
            ME.has_cards(Zone::Graveyard, 3),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(ANGEL, 0),
            THEM.controls(ELEMENTAL, 1),
        ]),
    Scenario::new("Nahiri's Wrath counts a card that madness exiled")
        .interaction(&[TEMPER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[WRATH, TEMPER, SWAMP])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(WRATH),
            ME.x(1),
            ME.target_count(1),
            ME.picks(TEMPER),
            ME.has(Zone::Exile, TEMPER, 1),
            Resolve,
            ME.has(Zone::Graveyard, TEMPER, 1),
            Resolve,
            THEM.controls(GIANT, 0),
        ]),
    Scenario::new("A copy of Nahiri's Wrath deals as much damage as the spell")
        .interaction(&[TWINCAST, ANGEL])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND])
        .hand(P0, &[WRATH, GIANT, SWAMP, TWINCAST])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.casts(WRATH),
            ME.x(1),
            ME.target_count(1),
            ME.picks(GIANT),
            ME.casts(TWINCAST),
            Resolve,
            stack(2),
            Resolve,
            THEM.controls(ANGEL, 0),
        ]),
];

/// "A creature card with mana value X or less, where X is 2 plus the sacrificed creature's mana
/// value" ([CR 608.2h]): "the effect uses the object's last known information." The spell is
/// exiled only as it resolves.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const SACRIFICED_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Eldritch Evolution finds a creature card worth two more and is exiled")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[EVOLUTION])
        .library(P0, &[ELEMENTAL, GIANT, LIONS])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 1),
            ME.has(Zone::Exile, EVOLUTION, 1),
        ]),
    Scenario::new("Eldritch Evolution finds nothing worth three more")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[EVOLUTION])
        .library(P0, &[ELEMENTAL])
        .actions(&[
            ME.casts(EVOLUTION),
            Resolve,
            ME.has(Zone::Library, ELEMENTAL, 1),
            ME.has(Zone::Exile, EVOLUTION, 1),
        ]),
    Scenario::new("Eldritch Evolution counts a sacrificed token as worth 0")
        .interaction(&[EVANGEL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, EVANGEL])
        .hand(P0, &[EVOLUTION])
        .library(P0, &[GIANT, BEARS])
        .actions(&[
            ME.activates(EVANGEL, 0),
            Resolve,
            ME.controls(HORROR, 1),
            ME.casts(EVOLUTION),
            ME.controls(HORROR, 0),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Eldritch Evolution may find nothing and is exiled all the same")
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[EVOLUTION])
        .library(P0, &[GIANT, LIONS])
        .actions(&[
            ME.casts(EVOLUTION),
            Resolve,
            ME.done_picking(),
            ME.has_cards(Zone::Library, 2),
            ME.has(Zone::Exile, EVOLUTION, 1),
        ]),
    Scenario::new("A countered Eldritch Evolution goes to the graveyard with its creature")
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[EVOLUTION])
        .library(P0, &[GIANT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(EVOLUTION),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, EVOLUTION, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Library, GIANT, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EVANGEL, SACRIFICED_WITH_THIS),
    (WRATH, DISCARDED_MANA_VALUE),
    (EVOLUTION, SACRIFICED_MANA_VALUE),
];
