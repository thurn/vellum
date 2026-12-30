//! Making another player play a card, with the mana of their lands alone, and controlling them
//! while the spell resolves ([`vellum_card::CastTerms::mana_only_from_lands`],
//! [`vellum_card::ControlSpan::ThisResolution`], [`vellum_card::ControlSpan::ThatSpellResolving`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const WORD: &str = names::WORD_OF_COMMAND;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const TOMB: &str = names::ANCIENT_TOMB;
const RING: &str = names::SOL_RING;
const GUIDE: &str = names::ELVISH_SPIRIT_GUIDE;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const BLAZE: &str = names::BLAZE;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const TUTOR: &str = names::DEMONIC_TUTOR;
const TWINCAST: &str = names::TWINCAST;
const VALLEY: &str = names::MOSSFIRE_VALLEY;
const TOWER: &str = names::PHYREXIAN_TOWER;
const GROWTH: &str = names::WILD_GROWTH;
const RITUAL: &str = names::DARK_RITUAL;

/// The caster's pick from the hand they look at.
const fn commands(card: &'static str) -> Action {
    ME.chooses(DecisionKind::ChooseObject, card)
}

/// Two Swamps and Word of Command for its caster.
const COMMANDING: Scenario = Scenario::new("Word of Command")
    .battlefield(P0, &[SWAMP, SWAMP])
    .hand(P0, &[WORD]);

/// Word of Command is cast on the only opponent and resolves up to the choice of a card.
const CAST: Action = ME.casts(WORD);

pub const SCENARIOS: &[Scenario] = &[
    COMMANDING
        .titled("Word of Command makes the opponent cast a creature spell on your turn")
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            CAST,
            Resolve,
            commands(BEARS),
            THEM.tapped(FOREST, 2),
            THEM.has(Zone::Hand, BEARS, 0),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    COMMANDING
        .titled("The caster of Word of Command chooses the targets of the spell")
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT, ISLAND])
        .actions(&[
            CAST,
            Resolve,
            commands(BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Resolve,
            THEM.life(17),
        ]),
    COMMANDING
        .titled("The caster of Word of Command makes the choices as the spell resolves")
        .interaction(&[TUTOR])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[TUTOR, FOREST])
        .library(P1, &[PLAINS, ISLAND, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(TUTOR),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: PLAINS }),
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    COMMANDING
        .titled("Word of Command does nothing more to an opponent with no cards in hand")
        .battlefield(P1, &[FOREST, FOREST])
        .actions(&[
            CAST,
            Resolve,
            ME.has(Zone::Graveyard, WORD, 1),
            stack(0),
            THEM.tapped(FOREST, 0),
        ]),
    COMMANDING
        .titled("A spell the opponent can't pay for stays in hand after Word of Command")
        .battlefield(P1, &[FOREST])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            CAST,
            Resolve,
            commands(BEARS),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.tapped(FOREST, 0),
            stack(0),
        ]),
    COMMANDING
        .titled("Word of Command plays no land on a turn that isn't the opponent's")
        .battlefield(P1, &[FOREST])
        .hand(P1, &[ISLAND, BEARS])
        .library(P1, &[PLAINS; 2])
        .actions(&[
            CAST,
            Resolve,
            commands(ISLAND),
            THEM.has(Zone::Hand, ISLAND, 1),
            THEM.controls(ISLAND, 0),
        ]),
    COMMANDING
        .titled("A land that Word of Command plays is the opponent's land for the turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[ISLAND, PLAINS, BOLT])
        .actions(&[
            THEM.passes(),
            CAST,
            Resolve,
            commands(ISLAND),
            THEM.controls(ISLAND, 1),
            // Passing and Lightning Bolt: no second land.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    COMMANDING
        .titled("Mana that isn't from a land doesn't pay under Word of Command")
        .interaction(&[RING])
        .battlefield(P1, &[FOREST, RING])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            CAST,
            Resolve,
            commands(BEARS),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.tapped(RING, 0),
        ]),
    COMMANDING
        .titled("A card in hand makes no mana under Word of Command")
        .interaction(&[GUIDE])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[BEARS, GUIDE])
        .actions(&[
            CAST,
            Resolve,
            commands(BEARS),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, GUIDE, 1),
        ]),
    COMMANDING
        .titled("Word of Command's caster can choose only an X that spends all the mana made")
        .interaction(&[TOMB, BLAZE])
        .battlefield(P1, &[TOMB, MOUNTAIN])
        .hand(P1, &[BLAZE, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(BLAZE),
            // 0 with the Mountain, or 2 with Ancient Tomb too.
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Resolve,
            THEM.life(16),
        ]),
    COMMANDING
        .titled("Mana may pay for another land's mana ability under Word of Command")
        .interaction(&[VALLEY])
        .battlefield(P1, &[VALLEY, ISLAND])
        .hand(P1, &[BEARS, PLAINS])
        .actions(&[
            CAST,
            Resolve,
            commands(BEARS),
            THEM.tapped(ISLAND, 1),
            THEM.tapped(VALLEY, 1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    COMMANDING
        .titled("A spell is cast for the one X that leaves no mana over under Word of Command")
        .interaction(&[TOMB, BLAZE, THALIA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, THALIA])
        .battlefield(P1, &[TOMB, MOUNTAIN])
        .hand(P1, &[BLAZE, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(BLAZE),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Resolve,
            THEM.life(17),
        ]),
    COMMANDING
        .titled("Phyrexian Tower sacrifices a creature for mana under Word of Command")
        .interaction(&[TOWER, TUTOR])
        .battlefield(P1, &[TOWER, BEARS])
        .hand(P1, &[TUTOR, FOREST])
        .library(P1, &[PLAINS, ISLAND, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(TUTOR),
            THEM.controls(BEARS, 0),
            THEM.tapped(TOWER, 1),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: PLAINS }),
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    COMMANDING
        .titled("Phyrexian Tower's mana can't be left over under Word of Command")
        .interaction(&[TOWER, RITUAL])
        .battlefield(P1, &[TOWER, BEARS])
        .hand(P1, &[RITUAL, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(RITUAL),
            THEM.has(Zone::Hand, RITUAL, 1),
            THEM.tapped(TOWER, 0),
            THEM.controls(BEARS, 1),
        ]),
    COMMANDING
        .titled("Mana that Wild Growth adds may stay unspent under Word of Command")
        .interaction(&[GROWTH, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST, MOUNTAIN])
        .hand(P1, &[GROWTH, BOLT, ISLAND])
        .actions(&[
            THEM.casts(GROWTH),
            THEM.targets(MOUNTAIN),
            Resolve,
            THEM.passes(),
            CAST,
            Resolve,
            commands(BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            THEM.tapped(MOUNTAIN, 1),
            Resolve,
            THEM.life(17),
        ]),
    COMMANDING
        .titled("A counterspell may target the Word of Command that has it cast")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL, FOREST])
        .actions(&[
            CAST,
            Resolve,
            commands(COUNTERSPELL),
            ME.has(Zone::Graveyard, WORD, 1),
            stack(1),
            // Its target has left the stack.
            Resolve,
            THEM.has(Zone::Graveyard, COUNTERSPELL, 1),
        ]),
    COMMANDING
        .titled("The controller of a spell cast on its player's own turn makes its choices")
        .interaction(&[TUTOR])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[TUTOR, FOREST])
        .library(P1, &[PLAINS, ISLAND, FOREST])
        .actions(&[
            THEM.passes(),
            CAST,
            Resolve,
            commands(TUTOR),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: PLAINS }),
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    COMMANDING
        .titled("Word of Command can make the opponent cast Word of Command")
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[WORD, ISLAND])
        .hand(P0, &[WORD, FOREST, PLAINS])
        .actions(&[
            CAST,
            Resolve,
            commands(WORD),
            Resolve,
            // P0 decides for P1, who looks at P0's hand: the Forest can be played on P0's turn.
            commands(FOREST),
            ME.controls(FOREST, 1),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    COMMANDING
        .titled("Two copies of Word of Command each control a player as a spell resolves")
        .interaction(&[TWINCAST, BOLT, TUTOR])
        .battlefield(P0, &[SWAMP, SWAMP, ISLAND, ISLAND])
        .hand(P0, &[WORD, TWINCAST])
        .battlefield(P1, &[MOUNTAIN, SWAMP, SWAMP])
        .hand(P1, &[BOLT, TUTOR])
        .library(P1, &[PLAINS, ISLAND, FOREST])
        .actions(&[
            CAST,
            ME.casts(TWINCAST),
            Resolve,
            Resolve,
            commands(TUTOR),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: PLAINS }),
            Resolve,
            commands(BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Resolve,
            THEM.life(17),
        ]),
    POD.titled("Word of Command commands one opponent of two")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[WORD])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .battlefield(P2, &[MOUNTAIN])
        .hand(P2, &[BOLT, FOREST])
        .actions(&[
            ME.casts(WORD),
            ME.targets_player(Player(P2)),
            Resolve,
            commands(BOLT),
            ME.targets_player(THEM),
            Player(P2).tapped(MOUNTAIN, 1),
            Resolve,
            Player(P1).life(37),
            Player(P1).has(Zone::Hand, BOLT, 1),
            Player(P2).life(40),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WORD, SCENARIOS)];
