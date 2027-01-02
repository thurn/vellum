//! What a tap of a land for mana makes: a triggered mana ability that adds mana of the land's type
//! and then has the land deal damage ([`vellum_card::Ability::after_added_mana`]), an effect that
//! replaces every type and amount (`ManaChange::ReplaceIfAtLeast` of one mana), and a mana ability
//! that taps X tokens for X mana.

use vellum_engine::card::{Colors, ManaColor};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const GREMLIN: &str = names::BARBFLARE_GREMLIN;
const CONTAMINATION: &str = names::CONTAMINATION;
const HAZEL: &str = names::HAZEL_OF_THE_ROOTBLOOM;
const TAPPED_GREMLIN: Permanent = Permanent::new(GREMLIN).tapped();
const SQUIRREL: &str = "Squirrel Token";
const TREASURE: &str = "Treasure Token";

/// "Whenever a player taps a land for mana, if this creature is tapped, that player adds one mana of
/// any type that land produced. Then that land deals 1 damage to that player."
const GREMLINS: &[Scenario] = &[
    Scenario::new(
        "A tapped Barbflare Gremlin adds mana to an opponent's Forest and has it deal damage",
    )
    .interaction(&[names::LLANOWAR_ELVES])
    .battlefield(P0, &[names::FOREST])
    .permanents(P1, &[TAPPED_GREMLIN])
    .hand(P0, &[names::LLANOWAR_ELVES, names::LLANOWAR_ELVES])
    .actions(&[
        ME.casts(names::LLANOWAR_ELVES),
        ME.life(19),
        THEM.life(20),
        ME.mana(ManaColor::Green, 1),
        Resolve,
        ME.casts(names::LLANOWAR_ELVES),
        ME.mana(ManaColor::Green, 0),
    ]),
    Scenario::new("An untapped Barbflare Gremlin does nothing as a land is tapped for mana")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::FOREST])
        .battlefield(P1, &[GREMLIN])
        .hand(P0, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(names::LLANOWAR_ELVES),
            ME.life(20),
            ME.mana(ManaColor::Green, 0),
        ]),
    // One tap pays for the spell, so the payment takes no second damage.
    Scenario::new("A payment under a tapped Barbflare Gremlin taps no land it does not need")
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .permanents(P1, &[TAPPED_GREMLIN])
        .hand(P0, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::GRIZZLY_BEARS),
            ME.tapped(names::FOREST, 1),
            ME.life(19),
        ]),
    Scenario::new("Two tapped Barbflare Gremlins each add mana and each have the land deal damage")
        .battlefield(P0, &[names::FOREST])
        .permanents(P1, &[TAPPED_GREMLIN, TAPPED_GREMLIN])
        .actions(&[
            ME.activates(names::FOREST, 0),
            ME.mana(ManaColor::Green, 3),
            ME.life(18),
        ]),
    Scenario::new("Barbflare Gremlin ignores an artifact tapped for mana")
        .interaction(&[names::SOL_RING])
        .battlefield(P0, &[names::SOL_RING])
        .permanents(P1, &[TAPPED_GREMLIN])
        .actions(&[
            ME.activates(names::SOL_RING, 0),
            ME.mana(ManaColor::Colorless, 2),
            ME.life(20),
        ]),
    // The land has left by the time it deals the damage (see CR 608.2h).
    Scenario::new("A land sacrificed for its mana deals Barbflare Gremlin's damage")
        .interaction(&[names::CRYSTAL_VEIN])
        .battlefield(P0, &[names::CRYSTAL_VEIN])
        .permanents(P1, &[TAPPED_GREMLIN])
        .actions(&[
            ME.activates(names::CRYSTAL_VEIN, 1),
            ME.mana(ManaColor::Colorless, 3),
            ME.life(19),
        ]),
    // Sacrificing Barbflare Gremlin removes it before the land makes mana (see CR 106.12a).
    Scenario::new("Barbflare Gremlin sacrificed for a land's mana has it deal no damage")
        .interaction(&[names::PHYREXIAN_TOWER])
        .battlefield(P0, &[names::PHYREXIAN_TOWER])
        .permanents(P0, &[TAPPED_GREMLIN])
        .actions(&[
            ME.activates(names::PHYREXIAN_TOWER, 1),
            ME.mana(ManaColor::Black, 2),
            ME.life(20),
        ]),
    // Paying {T} taps the creature before its ability triggers.
    Scenario::new("Barbflare Gremlin triggers as it is tapped for mana itself as a land")
        .interaction(&[names::ASHAYA_SOUL_OF_THE_WILD])
        .permanents(
            P0,
            &[
                Permanent::new(names::ASHAYA_SOUL_OF_THE_WILD).tapped(),
                Permanent::new(GREMLIN),
            ],
        )
        .hand(P0, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::GRIZZLY_BEARS),
            ME.tapped(GREMLIN, 1),
            ME.life(19),
        ]),
    // Each tap takes 1 life as its cost and deals 1 damage, so 3 life pays for one tap alone.
    Scenario::new("Damage from a tap counts against the life that other taps cost")
        .interaction(&[names::MANA_CONFLUENCE])
        .life(P0, 3)
        .battlefield(P0, &[names::MANA_CONFLUENCE, names::MANA_CONFLUENCE])
        .permanents(P1, &[TAPPED_GREMLIN])
        .hand(P0, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::GRIZZLY_BEARS),
            ME.tapped(names::MANA_CONFLUENCE, 1),
            ME.life(1),
        ]),
];

/// The same ability where its player can't pay life.
const GREMLIN_COSTS: &[Scenario] = &[
    // Damage is no cost, so a Forest still pays where no life can.
    Scenario::new("A Forest pays under Barbflare Gremlin although its player can't pay life")
        .interaction(&[names::MANA_CONFLUENCE, names::ANGEL_OF_JUBILATION])
        .battlefield(P0, &[names::MANA_CONFLUENCE, names::FOREST])
        .battlefield(P1, &[names::ANGEL_OF_JUBILATION])
        .permanents(P1, &[TAPPED_GREMLIN])
        .hand(P0, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::GRIZZLY_BEARS),
            ME.tapped(names::FOREST, 1),
            ME.life(19),
        ]),
];

/// "If a land is tapped for mana, it produces {B} instead of any other type and amount."
const CONTAMINATED: &[Scenario] = &[
    Scenario::new("Contamination has a land that makes two colors make one black mana")
        .interaction(&[names::AZORIUS_CHANCERY])
        .battlefield(P0, &[names::AZORIUS_CHANCERY, names::FOREST])
        .battlefield(P1, &[CONTAMINATION])
        .actions(&[
            ME.activates(names::FOREST, 0),
            ME.mana(ManaColor::Black, 1),
            ME.mana(ManaColor::Green, 0),
            ME.activates(names::AZORIUS_CHANCERY, 2),
            ME.mana(ManaColor::Black, 2),
            ME.mana(ManaColor::White, 0),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Contamination leaves the mana of an artifact alone")
        .interaction(&[names::SOL_RING])
        .battlefield(P0, &[names::SOL_RING])
        .battlefield(P1, &[CONTAMINATION])
        .actions(&[
            ME.activates(names::SOL_RING, 0),
            ME.mana(ManaColor::Colorless, 2),
            ME.mana(ManaColor::Black, 0),
        ]),
    // The land made {B}, so that is the type Mana Flare adds.
    Scenario::new("Mana Flare adds black mana to a land under Contamination")
        .interaction(&[names::MANA_FLARE])
        .battlefield(P0, &[names::MANA_FLARE, names::FOREST])
        .battlefield(P1, &[CONTAMINATION])
        .actions(&[
            ME.activates(names::FOREST, 0),
            ME.mana(ManaColor::Black, 2),
            ME.mana(ManaColor::Green, 0),
        ]),
];

/// "{T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors."
const TAPPED_TOKENS: &[Scenario] = &[
    Scenario::new("Hazel of the Rootbloom taps two of three tokens for a red and a blue mana")
        .interaction(&[names::CHITTERSPITTER, names::STRIKE_IT_RICH])
        .battlefield(P0, &[HAZEL])
        .permanents(
            P0,
            &[
                Permanent::token(SQUIRREL).sick(),
                Permanent::token(SQUIRREL),
                Permanent::token(TREASURE),
            ],
        )
        .library(P1, &[names::CHITTERSPITTER, names::STRIKE_IT_RICH])
        .actions(&[
            ME.activates(HAZEL, 0),
            ME.picks_up_to(SQUIRREL),
            ME.picks_up_to(TREASURE),
            ME.done_picking(),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Blue, 1),
            ME.life(18),
            ME.tapped(HAZEL, 1),
            ME.tapped(SQUIRREL, 1),
            ME.tapped(TREASURE, 1),
        ]),
    Scenario::new("Hazel of the Rootbloom's mana pays for a spell")
        .interaction(&[names::CHITTERSPITTER])
        .battlefield(P0, &[HAZEL])
        .permanents(
            P0,
            &[Permanent::token(SQUIRREL), Permanent::token(SQUIRREL)],
        )
        .hand(P0, &[names::GRIZZLY_BEARS])
        .library(P1, &[names::CHITTERSPITTER])
        .actions(&[
            ME.activates(HAZEL, 0),
            ME.picks_up_to(SQUIRREL),
            ME.picks_up_to(SQUIRREL),
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::GREEN),
            ME.casts(names::GRIZZLY_BEARS),
            Resolve,
            ME.controls(names::GRIZZLY_BEARS, 1),
            ME.mana(ManaColor::Green, 0),
            ME.life(18),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GREMLIN, GREMLINS),
    (GREMLIN, GREMLIN_COSTS),
    (CONTAMINATION, CONTAMINATED),
    (HAZEL, TAPPED_TOKENS),
];
