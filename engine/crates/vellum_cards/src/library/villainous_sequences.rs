//! Several villainous choices in one resolution: each opponent's in turn order, each creature's
//! controller's, and a choice after the object it is about has moved.
//!
//! As [CR 701.55d] says, "If a spell or ability instructs multiple players to face a villainous
//! choice, those players do so in APNAP order. The entire process described in rules 701.55a–c is
//! performed for each player in turn."
//!
//! [CR 701.55d]: https://yawgatog.com/resources/magic-rules/#R70155d

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const EMPEROR: &str = names::THE_DALEK_EMPEROR;
const DAVROS: &str = names::DAVROS_DALEK_CREATOR;
const SYCORAX: &str = names::SYCORAX_COMMANDER;
const MARA: &str = names::ENSNARED_BY_THE_MARA;
const FAMILY: &str = names::HUNTED_BY_THE_FAMILY;
const MASTER: &str = names::THE_MASTER_GALLIFREYS_END;
const ENDS: &str = names::THIS_IS_HOW_IT_ENDS;
const DALEK: &str = "Dalek Token";
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const OGRE: &str = names::GRAY_OGRE;
const GIANT: &str = names::HILL_GIANT;
const ORNITHOPTER: &str = names::ORNITHOPTER;

/// The second and third player of a three-seat game, in turn order from the first.
const SECOND: Player = Player(P1);
const THIRD: Player = Player(P2);

const fn option(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

const EMPEROR_SCENARIOS: &[Scenario] = &[
    POD.titled("the second opponent chooses after the first has sacrificed a creature")
        .interaction(&[ADELINE, URZA, REKI, OGRE])
        .battlefield(P0, &[EMPEROR])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[OGRE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            option(SECOND, 0),
            option(THIRD, 1),
            SECOND.has(Zone::Graveyard, BEARS, 1),
            THIRD.controls(OGRE, 1),
            ME.controls(DALEK, 1),
            stack(0),
        ]),
    Scenario::new("a player with no creature may choose to sacrifice one, and no Dalek is made")
        .battlefield(P0, &[EMPEROR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            option(THEM, 0),
            ME.controls(DALEK, 0),
            stack(0),
        ]),
];

/// Lightning Bolt costs the second player 3 life, and Shock costs the third one only 2.
const DAVROS_SCENARIOS: &[Scenario] = &[
    POD.titled("only the opponent who lost 3 life this turn faces the villainous choice")
        .interaction(&[ADELINE, URZA, REKI, BOLT, names::SHOCK])
        .battlefield(P0, &[DAVROS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, names::SHOCK])
        .hand(P1, &[names::FOREST])
        .hand(P2, &[names::FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(SECOND),
            Resolve,
            ME.casts(names::SHOCK),
            ME.targets_player(THIRD),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            option(SECOND, 1),
            SECOND.has(Zone::Graveyard, names::FOREST, 1),
            THIRD.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Hand, 0),
            ME.controls(DALEK, 1),
            stack(0),
        ]),
    Scenario::new("no opponent lost 3 life, so no Dalek is made and nobody chooses")
        .interaction(&[names::SHOCK])
        .battlefield(P0, &[DAVROS, names::MOUNTAIN])
        .hand(P0, &[names::SHOCK])
        .hand(P1, &[names::FOREST])
        .actions(&[
            ME.casts(names::SHOCK),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            ME.controls(DALEK, 0),
            stack(0),
        ]),
];

const SYCORAX_LANDS: [&str; 4] = [names::SWAMP, names::MOUNTAIN, names::SWAMP, names::MOUNTAIN];

const SYCORAX_SCENARIOS: &[Scenario] = &[
    POD.titled("each opponent's discards and hand are counted for that opponent alone")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &SYCORAX_LANDS)
        .hand(P0, &[SYCORAX])
        .hand(P1, &[names::FOREST, names::FOREST, names::FOREST])
        .library(P1, &[names::ISLAND, names::SWAMP, names::PLAINS])
        .hand(P2, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.casts(SYCORAX),
            Resolve,
            Resolve,
            option(SECOND, 0),
            option(THIRD, 1),
            SECOND.has(Zone::Graveyard, names::FOREST, 3),
            SECOND.has_cards(Zone::Hand, 2),
            THIRD.life(38),
            THIRD.has_cards(Zone::Hand, 2),
            stack(0),
        ]),
    Scenario::new("a player with no hand discards nothing and draws nothing")
        .battlefield(P0, &SYCORAX_LANDS)
        .hand(P0, &[SYCORAX])
        .library(P1, &[names::ISLAND, names::SWAMP])
        .actions(&[
            ME.casts(SYCORAX),
            Resolve,
            Resolve,
            option(THEM, 0),
            THEM.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Library, 2),
            THEM.life(20),
        ]),
    Scenario::new("a player who faces the choice twice discards what the first one drew")
        .interaction(&[names::THE_VALEYARD])
        .battlefield(
            P0,
            &[
                names::THE_VALEYARD,
                SYCORAX_LANDS[0],
                SYCORAX_LANDS[1],
                SYCORAX_LANDS[2],
                SYCORAX_LANDS[3],
            ],
        )
        .hand(P0, &[SYCORAX])
        .hand(P1, &[names::FOREST, names::FOREST, names::FOREST])
        .library(
            P1,
            &[names::ISLAND, names::SWAMP, names::PLAINS, names::ISLAND],
        )
        .actions(&[
            ME.casts(SYCORAX),
            Resolve,
            Resolve,
            option(THEM, 0),
            option(THEM, 0),
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Graveyard, 5),
        ]),
];

const MARA_LANDS: [&str; 4] = [names::MOUNTAIN; 4];

const MARA_SCENARIOS: &[Scenario] = &[
    POD.titled("a card cast from one opponent's library waits while the next opponent chooses")
        .interaction(&[ADELINE, URZA, REKI, OGRE])
        .battlefield(P0, &MARA_LANDS)
        .hand(P0, &[MARA])
        .library(P1, &[names::FOREST, BEARS, names::ISLAND])
        .library(
            P2,
            &[OGRE, names::FOREST, BEARS, names::FOREST, names::ISLAND],
        )
        .actions(&[
            ME.casts(MARA),
            Resolve,
            option(SECOND, 0),
            ME.chooses(DecisionKind::CastOffer, BEARS),
            option(THIRD, 1),
            THIRD.life(35),
            THIRD.has_cards(Zone::Exile, 4),
            SECOND.has(Zone::Exile, names::FOREST, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a player with an empty library exiles nothing and is dealt no damage")
        .battlefield(P0, &MARA_LANDS)
        .hand(P0, &[MARA])
        .library(P1, &[])
        .actions(&[
            ME.casts(MARA),
            Resolve,
            option(THEM, 1),
            THEM.life(20),
            THEM.has_cards(Zone::Exile, 0),
            stack(0),
        ]),
    Scenario::new("a library with no nonland card is exiled whole and nothing is cast")
        .battlefield(P0, &MARA_LANDS)
        .hand(P0, &[MARA])
        .library(P1, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(MARA),
            Resolve,
            option(THEM, 0),
            THEM.has_cards(Zone::Exile, 2),
            stack(0),
        ]),
];

const FAMILY_LANDS: [&str; 7] = [names::ISLAND; 7];

const FAMILY_SCENARIOS: &[Scenario] = &[
    POD.titled("each opponent chooses for the creature they control in turn order")
        .interaction(&[ADELINE, URZA, REKI, OGRE])
        .battlefield(P0, &FAMILY_LANDS)
        .hand(P0, &[FAMILY])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[OGRE])
        .actions(&[
            ME.casts(FAMILY),
            ME.target_count(2),
            ME.targets(BEARS),
            Resolve,
            option(SECOND, 0),
            option(THIRD, 1),
            SECOND.pt(BEARS, 1, 1),
            ME.controls(OGRE, 1),
            ME.controls(BEARS, 0),
            stack(0),
        ]),
    Scenario::new("a creature stays a 1/1 white Human after the turn and is an Angel no longer")
        .interaction(&[names::SERRA_ANGEL])
        .battlefield(P0, &FAMILY_LANDS)
        .hand(P0, &[FAMILY])
        .battlefield(P1, &[names::SERRA_ANGEL])
        .actions(&[
            ME.casts(FAMILY),
            ME.target_count(1),
            Resolve,
            option(THEM, 0),
            THEM.pt(names::SERRA_ANGEL, 1, 1),
            THEM.has_subtype(names::SERRA_ANGEL, vellum_card::Subtype::Human, true),
            THEM.has_subtype(names::SERRA_ANGEL, vellum_card::Subtype::Angel, false),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.pt(names::SERRA_ANGEL, 1, 1),
        ]),
    Scenario::new("an artifact creature that becomes a Human creature is no longer an artifact")
        .interaction(&[names::MEMNITE, names::SHATTER])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[FAMILY, names::SHATTER])
        .battlefield(P1, &[ORNITHOPTER, names::MEMNITE])
        .actions(&[
            ME.casts(FAMILY),
            ME.target_count(1),
            ME.targets(ORNITHOPTER),
            Resolve,
            option(THEM, 0),
            // Memnite is the only artifact left to target.
            ME.casts(names::SHATTER),
            Resolve,
            THEM.controls(ORNITHOPTER, 1),
            THEM.has(Zone::Graveyard, names::MEMNITE, 1),
        ]),
];

const MASTER_SCENARIOS: &[Scenario] = &[
    POD.titled("the opponent with the most life chooses though the controller has more")
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .life(P1, 30)
        .life(P2, 35)
        .battlefield(P0, &[MASTER, ORNITHOPTER, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            option(THIRD, 1),
            THIRD.life(35),
            ME.controls(ORNITHOPTER, 1),
            ME.has(Zone::Exile, ORNITHOPTER, 1),
            stack(0),
        ]),
    POD.titled("the controller picks one of two opponents tied for the most life")
        .interaction(&[ADELINE, URZA, REKI, BOLT])
        .battlefield(P0, &[MASTER, ORNITHOPTER, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(ORNITHOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.chooses_player(THIRD),
            option(THIRD, 0),
            THIRD.life(36),
            SECOND.life(40),
            ME.controls(ORNITHOPTER, 0),
            stack(0),
        ]),
    Scenario::new("the token copies the exiled card and not what the creature was a copy of")
        .interaction(&[
            names::PHYREXIAN_METAMORPH,
            names::SERRA_ANGEL,
            names::SHATTER,
        ])
        .battlefield(
            P0,
            &[
                MASTER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::PHYREXIAN_METAMORPH, names::SHATTER])
        .battlefield(P1, &[names::SERRA_ANGEL])
        .actions(&[
            ME.casts(names::PHYREXIAN_METAMORPH),
            // Its Phyrexian mana is paid with mana.
            option(ME, 0),
            Resolve,
            ME.picks_up_to(names::SERRA_ANGEL),
            ME.casts(names::SHATTER),
            Resolve,
            Resolve,
            ME.yes(),
            option(THEM, 1),
            // The token is a Metamorph, which enters as a copy in its turn.
            ME.done_picking(),
            ME.controls(names::SERRA_ANGEL, 0),
            ME.has(Zone::Exile, names::PHYREXIAN_METAMORPH, 1),
        ]),
    Scenario::new("an artifact that is no creature is put into a graveyard and nothing triggers")
        .interaction(&[names::SOL_RING, names::SHATTER])
        .battlefield(P0, &[MASTER, names::MOUNTAIN, names::MOUNTAIN])
        .permanents(P0, &[Permanent::new(names::SOL_RING).tapped()])
        .hand(P0, &[names::SHATTER])
        .actions(&[
            ME.casts(names::SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, names::SOL_RING, 1),
            stack(0),
        ]),
    Scenario::new(
        "the card stays in the graveyard when its controller declines, and nobody chooses",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[MASTER, ORNITHOPTER, names::MOUNTAIN])
    .hand(P0, &[BOLT])
    .actions(&[
        ME.casts(BOLT),
        ME.targets(ORNITHOPTER),
        Resolve,
        Resolve,
        ME.no(),
        ME.has(Zone::Graveyard, ORNITHOPTER, 1),
        THEM.life(20),
        stack(0),
    ]),
];

const ENDS_LANDS: [&str; 4] = [names::SWAMP; 4];

const ENDS_SCENARIOS: &[Scenario] = &[
    Scenario::new("the owner of the shuffled creature shuffles in another one of their choice")
        .battlefield(P0, &ENDS_LANDS)
        .hand(P0, &[ENDS])
        .battlefield(P1, &[BEARS, OGRE, GIANT])
        .interaction(&[OGRE, GIANT])
        .actions(&[
            ME.casts(ENDS),
            ME.targets(BEARS),
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            option(THEM, 1),
            THEM.deciding(DecisionKind::ChooseObject, 2),
            THEM.picks(GIANT),
            advance_to(1, TurnStep::End),
            THEM.controls(BEARS, 0),
            THEM.controls(OGRE, 1),
            THEM.controls(GIANT, 0),
            THEM.has_cards(Zone::Library, 3),
            THEM.life(20),
            stack(0),
        ]),
    Scenario::new("a creature its owner lost control of may be shuffled, but not another player's")
        .interaction(&[OGRE, GIANT, names::ACT_OF_TREASON])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                BEARS,
            ],
        )
        .hand(P0, &[ENDS, names::ACT_OF_TREASON])
        .battlefield(P1, &[props::VANILLA.card, OGRE, GIANT])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(OGRE),
            Resolve,
            ME.casts(ENDS),
            ME.targets(props::VANILLA.card),
            Resolve,
            option(THEM, 1),
            THEM.deciding(DecisionKind::ChooseObject, 2),
            THEM.picks(OGRE),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.controls(OGRE, 0),
            ME.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
            THEM.has_cards(Zone::Library, 3),
        ]),
    Scenario::new("an owner with no other creature may choose to shuffle one, and nothing happens")
        .battlefield(P0, &ENDS_LANDS)
        .hand(P0, &[ENDS])
        .battlefield(P1, &[props::GREEN_CREATURE.card])
        .actions(&[
            ME.casts(ENDS),
            Resolve,
            option(THEM, 1),
            advance_to(1, TurnStep::End),
            THEM.life(20),
            THEM.has_cards(Zone::Library, 2),
            stack(0),
        ]),
    Scenario::new("the last known owner of the shuffled creature loses 5 life")
        .battlefield(P0, &ENDS_LANDS)
        .hand(P0, &[ENDS])
        .battlefield(P1, &[props::GREEN_CREATURE.card])
        .actions(&[
            ME.casts(ENDS),
            Resolve,
            option(THEM, 0),
            THEM.life(15),
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EMPEROR, EMPEROR_SCENARIOS),
    (DAVROS, DAVROS_SCENARIOS),
    (SYCORAX, SYCORAX_SCENARIOS),
    (MARA, MARA_SCENARIOS),
    (FAMILY, FAMILY_SCENARIOS),
    (MASTER, MASTER_SCENARIOS),
    (ENDS, ENDS_SCENARIOS),
];
