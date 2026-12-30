//! A name and a creature type an Equipment chooses each time it becomes attached to a creature
//! ([`vellum_card::Replaced::ThisAttaches`]), which the equipped creature then has: Psychic Paper.
//! Also a creature with the activated and triggered abilities of the card exiled with it, for as
//! long as that card stays in exile: Idris, Soul of the TARDIS.

use vellum_engine::card::Subtype;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const PAPER: &str = names::PSYCHIC_PAPER;
const THEFT: &str = names::MAGNETIC_THEFT;
/// "When this creature enters, return target Equipment card from your graveyard to the battlefield
/// attached to this creature."
const SNUFFLER: &str = names::MAGNETIC_SNUFFLER;
const IDRIS: &str = names::IDRIS_SOUL_OF_THE_TARDIS;
/// "{U}, Sacrifice this artifact: Draw a card." and "When this artifact is put into a graveyard from
/// the battlefield, draw a card." Its mana value is 3.
const IMPLEMENT: &str = names::IMPLEMENT_OF_EXAMINATION;
/// "{1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different
/// mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform
/// it." Its mana value is 2.
const GATEWAY: &str = names::AZORS_GATEWAY;
/// "Creatures you control have haste."
const FERVOR: &str = names::FERVOR;
/// "When this creature dies, create a 1/1 white Spirit creature token with flying." Its mana value
/// is 1.
const TRAVELER: &str = names::DOOMED_TRAVELER;
const JASMINE: &str = names::JASMINE_BOREAL;
const JEDIT: &str = names::JEDIT_OJANEN;
const TREASON: &str = names::ACT_OF_TREASON;
const PULL: &str = names::PULL_FROM_ETERNITY;
const BLADE: &str = names::DOOM_BLADE;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/1 with flying.
const FLIER: &str = props::FLIER.card;
/// A 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
/// Which of Psychic Paper's abilities is its equip ability.
const EQUIP: u8 = 4;

/// "As this Equipment becomes attached to a creature, choose a creature card name and a creature
/// type." The names replace the creature's own ([CR 612.8]), and so do the types ([CR 205.1a]).
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
/// [CR 612.8]: https://yawgatog.com/resources/magic-rules/#R6128
const NAMED: &[Scenario] = &[
    Scenario::new("Psychic Paper chooses again as it moves, and the last choices count")
        .battlefield(P0, &[PAPER, BEARS, WOLF, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.activates(PAPER, EQUIP),
            ME.targets(BEARS),
            Resolve,
            ME.names(FLIER),
            ME.chooses_named("Wolf"),
            // The choices use no stack.
            stack(0),
            ME.has_subtype(BEARS, Subtype::Wolf, true),
            ME.has_subtype(BEARS, Subtype::Bear, false),
            ME.pt(BEARS, 2, 2),
            ME.activates(PAPER, EQUIP),
            ME.targets(WOLF),
            Resolve,
            ME.names(BEARS),
            ME.chooses_named("Spirit"),
            // The first creature is a Bear again, and the other has the type chosen last.
            ME.has_subtype(BEARS, Subtype::Bear, true),
            ME.has_subtype(BEARS, Subtype::Wolf, false),
            ME.has_subtype(WOLF, Subtype::Spirit, true),
            ME.has_subtype(WOLF, Subtype::Wolf, false),
        ]),
    // Two legendary creatures with one name can't both stay ([CR 704.5j]).
    //
    // [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
    Scenario::new("Psychic Paper gives a legendary creature the name of another")
        .interaction(&[JASMINE, JEDIT])
        .battlefield(P0, &[PAPER, JEDIT, JASMINE, ISLAND, ISLAND])
        .actions(&[
            ME.activates(PAPER, EQUIP),
            ME.targets(JASMINE),
            Resolve,
            ME.names(JEDIT),
            ME.chooses_named("Cat"),
            ME.picks(JEDIT),
            ME.controls(JEDIT, 1),
            ME.controls(JASMINE, 0),
            ME.controls(PAPER, 1),
        ]),
    // The two chosen names may differ, so the legend rule takes neither creature.
    Scenario::new("Two Psychic Papers that each name a card outside the game give no shared name")
        .interaction(&[JASMINE, JEDIT, TREASON])
        .battlefield(
            P0,
            &[
                PAPER, JASMINE, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[PAPER, JEDIT, ISLAND, ISLAND])
        .hand(P0, &[TREASON])
        .library(P0, &[ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(PAPER, EQUIP),
            Resolve,
            THEM.names_another_card(),
            THEM.chooses_named("Cat"),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(PAPER, EQUIP),
            Resolve,
            ME.names_another_card(),
            ME.chooses_named("Cat"),
            ME.casts(TREASON),
            ME.targets(JEDIT),
            // The other Psychic Paper gives ward {1}.
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(JASMINE, 1),
            ME.controls(JEDIT, 1),
            ME.has_subtype(JASMINE, Subtype::Cat, true),
        ]),
    Scenario::new("Psychic Paper's controller chooses when an opponent attaches it")
        .interaction(&[THEFT])
        .battlefield(P0, &[PAPER, FLIER])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P1, &[THEFT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(THEFT),
            THEM.targets(BEARS),
            Resolve,
            ME.names(FLIER),
            ME.chooses_named("Spirit"),
            THEM.has_subtype(BEARS, Subtype::Spirit, true),
            THEM.has_subtype(BEARS, Subtype::Bear, false),
        ]),
    // It becomes attached as it enters, so it chooses then too.
    Scenario::new("Psychic Paper that enters attached to a creature chooses as it enters")
        .interaction(&[SNUFFLER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[FLIER])
        .graveyard(P0, &[PAPER])
        .hand(P0, &[SNUFFLER])
        .actions(&[
            ME.casts(SNUFFLER),
            Resolve,
            Resolve,
            ME.names(FLIER),
            ME.chooses_named("Spirit"),
            ME.has_subtype(SNUFFLER, Subtype::Spirit, true),
        ]),
    Scenario::new("Psychic Paper among three players is chosen for by its controller")
        .interaction(&[THEFT])
        .seats(3)
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[BEARS])
        .command_zone(P1, &[BEARS])
        .command_zone(P2, &[BEARS])
        .battlefield(P0, &[PAPER])
        .battlefield(P1, &[MOUNTAIN])
        .battlefield(P2, &[WOLF])
        .hand(P1, &[THEFT])
        .actions(&[
            Player(P1).casts(THEFT),
            Resolve,
            Player(P0).names(BEARS),
            Player(P0).chooses_named("Bear"),
            Player(P2).has_subtype(WOLF, Subtype::Bear, true),
            Player(P2).has_subtype(WOLF, Subtype::Wolf, false),
        ]),
];

/// P0 casts Idris with Implement of Examination, the one other artifact, to exile.
const EXILING: Scenario = Scenario::new("exiling")
    .battlefield(P0, &[IMPLEMENT, ISLAND, ISLAND, MOUNTAIN, PLAINS])
    .hand(P0, &[IDRIS])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND]);

/// "Idris has all activated and triggered abilities of the exiled card and gets +X/+X, where X is
/// the exiled card's mana value."
const BORROWED: &[Scenario] = &[
    EXILING
        .titled("Idris dies with the exiled card's ability and gives the card back")
        .interaction(&[IMPLEMENT, BLADE])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(IDRIS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, IMPLEMENT, 1),
            ME.pt(IDRIS, 6, 6),
            ME.has_cards(Zone::Hand, 0),
            ME.passes(),
            THEM.casts(BLADE),
            Resolve,
            ME.controls(IMPLEMENT, 1),
            // Idris had the ability as she died, and the Implement came back.
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    EXILING
        .titled("Idris activates the exiled card's ability, which sacrifices her")
        .interaction(&[IMPLEMENT])
        .battlefield(P0, &[IMPLEMENT, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .actions(&[
            ME.casts(IDRIS),
            Resolve,
            Resolve,
            ME.activates_lent(IDRIS, 0, 0),
            // "This artifact" is Idris in the abilities she borrows, so both of them draw.
            ME.controls(IDRIS, 0),
            ME.controls(IMPLEMENT, 1),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    EXILING
        .titled("Idris loses the abilities and the bonus once the exiled card leaves exile")
        .interaction(&[IMPLEMENT, PULL, BLADE])
        .hand(P0, &[IDRIS, PULL])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(IDRIS),
            Resolve,
            Resolve,
            ME.pt(IDRIS, 6, 6),
            ME.casts(PULL),
            Resolve,
            ME.has(Zone::Graveyard, IMPLEMENT, 1),
            ME.pt(IDRIS, 3, 3),
            ME.passes(),
            THEM.casts(BLADE),
            // Nothing triggers, and a card that has left exile does not return.
            stack(0),
            ME.controls(IMPLEMENT, 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// The cards that Idris exiles with an ability she borrowed are linked to that ability, not to her
/// own ([CR 607.5]): "If an object acquires a pair of linked abilities as part of the same effect,
/// the abilities will be similarly linked to one another on that object even though they weren't
/// printed on that object. They can't be linked to any other ability, regardless of what other
/// abilities the object may currently have or may have had in the past."
///
/// [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
const BORROWED_EXILE: &[Scenario] = &[
    Scenario::new("A card Idris exiles with a borrowed ability lends her nothing")
        .interaction(&[GATEWAY, FERVOR, TRAVELER, BLADE])
        .battlefield(P0, &[GATEWAY, FERVOR, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[IDRIS, TRAVELER])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.casts(IDRIS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, GATEWAY, 1),
            ME.pt(IDRIS, 5, 5),
            ME.activates_lent(IDRIS, 0, 0),
            Resolve,
            ME.picks(TRAVELER),
            ME.has(Zone::Exile, TRAVELER, 1),
            ME.pt(IDRIS, 5, 5),
            ME.passes(),
            THEM.casts(BLADE),
            // Idris did not have Doomed Traveler's triggered ability as she died.
            stack(0),
            ME.controls(GATEWAY, 1),
            ME.has(Zone::Exile, TRAVELER, 1),
        ]),
    // That the borrowed ability does not count the Gateway itself is a test in
    // `tests/borrowed_links.rs`, since XMage and Forge both count it.
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(PAPER, NAMED), (IDRIS, BORROWED), (IDRIS, BORROWED_EXILE)];
