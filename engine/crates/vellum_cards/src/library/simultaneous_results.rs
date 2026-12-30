//! What each player contributed to one simultaneous action, read afterward: the creatures each
//! lost to one destruction, the total power that every player's sacrifice came to, who discarded
//! the greatest mana value, and a reflexive trigger for each card drawn
//! ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const TEMPEST: &str = names::DEADLY_TEMPEST;
const DREDGE: &str = names::DREDGE_THE_MIRE;
const RICHES: &str = names::EXPLOSION_OF_RICHES;
const PIT: &str = names::REIGN_OF_THE_PIT;
const SPECTER: &str = names::SCYTHE_SPECTER;
const WORM: &str = names::SKULLSLITHER_WORM;
const VOICE: &str = names::VOICE_OF_MANY;
const TREASON: &str = names::ACT_OF_TREASON;
const COLOSSUS: &str = names::DARKSTEEL_COLOSSUS;
const SCALES: &str = names::HARDENED_SCALES;
const NARSET: &str = names::NARSET_PARTER_OF_VEILS;
const REFLECTION: &str = names::THOUGHT_REFLECTION;
const IMP: &str = names::STINKWEED_IMP;
/// A 2/2 with mana value 2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 0/2 with mana value 0.
const THOPTER: &str = names::ORNITHOPTER;
/// A 3/3 with mana value 2.
const WATCHWOLF: &str = names::WATCHWOLF;
/// A -1/3.
const RUMBLER: &str = names::CHAR_RUMBLER;
const DEMON: &str = "Demon Token";
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const SWAMPS: &[&str] = &[SWAMP; 6];
const MOUNTAINS: &[&str] = &[MOUNTAIN; 6];
const DECK: &[&str] = &[FOREST; 8];

/// The third player of a three-seat game.
const THIRD: Player = Player(P2);

const DESTROYED: &[Scenario] = &[
    Scenario::new("Deadly Tempest counts for each player only the creatures it destroyed")
        .interaction(&[COLOSSUS])
        .seats(3)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .hand(P0, &[TEMPEST])
        .battlefield(P1, &[BEARS, BEARS, COLOSSUS])
        .actions(&[
            ME.casts(TEMPEST),
            Resolve,
            ME.life(19),
            THEM.life(18),
            THIRD.life(20),
            THEM.controls(COLOSSUS, 1),
        ]),
    // The life is lost by whoever controlled the creature, not by its owner.
    Scenario::new("Deadly Tempest counts a stolen creature for the player who stole it")
        .interaction(&[TREASON])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[TREASON, TEMPEST])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(TEMPEST),
            Resolve,
            ME.life(19),
            THEM.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const DREDGED: &[Scenario] = &[
    Scenario::new("Dredge the Mire takes one creature card of each opponent's choice")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[DREDGE])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BEARS, THOPTER])
        .graveyard(P2, &[THOPTER, WATCHWOLF])
        .actions(&[
            ME.casts(DREDGE),
            Resolve,
            THEM.picks(THOPTER),
            ME.controls(THOPTER, 0),
            THIRD.picks(WATCHWOLF),
            ME.controls(THOPTER, 1),
            ME.controls(WATCHWOLF, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THIRD.has(Zone::Graveyard, THOPTER, 1),
        ]),
    Scenario::new("Dredge the Mire passes over an opponent with no creature card")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[DREDGE])
        .graveyard(P1, &[FOREST])
        .graveyard(P2, &[BEARS, THOPTER])
        .actions(&[
            ME.casts(DREDGE),
            Resolve,
            THIRD.picks(BEARS),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, FOREST, 1),
        ]),
];

const DRAWN: &[Scenario] = &[
    Scenario::new("Explosion of Riches triggers once for each card drawn")
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            THEM.yes(),
            stack(2),
            Resolve,
            THEM.life(15),
            Resolve,
            THEM.life(10),
        ]),
    Scenario::new("Explosion of Riches triggers for your own card when the offer is declined")
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            THEM.no(),
            stack(1),
            Resolve,
            THEM.life(15),
        ]),
    // A draw replaced by dredge drew no card.
    Scenario::new("Explosion of Riches doesn't trigger for a draw that dredge replaced")
        .interaction(&[IMP])
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .graveyard(P0, &[IMP])
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            ME.picks_up_to(IMP),
            THEM.yes(),
            stack(1),
            ME.has(Zone::Hand, IMP, 1),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("Explosion of Riches triggers for both cards of a doubled draw")
        .interaction(&[REFLECTION])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[REFLECTION])
        .hand(P0, &[RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            THEM.yes(),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(5),
        ]),
    // Narset's opponents can't draw more than one card each turn, and P1 has drawn it.
    Scenario::new("Explosion of Riches offers nothing to a player who can't draw")
        .interaction(&[NARSET])
        .battlefield(P0, &[MOUNTAIN; 12])
        .permanents(P0, &[Permanent::new(NARSET)])
        .hand(P0, &[RICHES, RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            THEM.yes(),
            stack(2),
            Resolve,
            Resolve,
            ME.casts(RICHES),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(5),
        ]),
    Scenario::new("Explosion of Riches asks each other player in turn order")
        .seats(3)
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[RICHES])
        .library(P0, DECK)
        .library(P1, DECK)
        .library(P2, DECK)
        .actions(&[
            ME.casts(RICHES),
            Resolve,
            THEM.no(),
            THIRD.yes(),
            stack(2),
            THIRD.has(Zone::Hand, FOREST, 1),
            THEM.has(Zone::Hand, FOREST, 0),
            Resolve,
            Resolve,
            ME.life(20),
        ]),
];

const SACRIFICED: &[Scenario] = &[
    Scenario::new("Reign of the Pit adds the powers of every player's sacrifice")
        .seats(3)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .hand(P0, &[PIT])
        .battlefield(P1, &[WATCHWOLF, THOPTER])
        .actions(&[
            ME.casts(PIT),
            Resolve,
            THEM.picks(WATCHWOLF),
            ME.token_pt(DEMON, 5, 5),
            THEM.controls(THOPTER, 1),
        ]),
    // Only the total is brought up to zero, not each power.
    Scenario::new("Reign of the Pit subtracts a negative power from the total")
        .interaction(&[RUMBLER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, WATCHWOLF])
        .hand(P0, &[PIT])
        .battlefield(P1, &[RUMBLER])
        .actions(&[ME.casts(PIT), Resolve, ME.token_pt(DEMON, 2, 2)]),
    Scenario::new("Reign of the Pit makes a 0/0 Demon of a negative total")
        .interaction(&[RUMBLER])
        .battlefield(P0, SWAMPS)
        .hand(P0, &[PIT])
        .battlefield(P1, &[RUMBLER])
        .actions(&[
            ME.casts(PIT),
            Resolve,
            THEM.has(Zone::Graveyard, RUMBLER, 1),
            ME.controls(DEMON, 0),
        ]),
];

const fn at(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const DISCARDED: &[Scenario] = &[
    Scenario::new("Scythe Specter has every player tied for the greatest discard lose life")
        .seats(3)
        .battlefield(P0, &[SPECTER])
        .hand(P1, &[BEARS])
        .hand(P2, &[WATCHWOLF])
        .actions(&[
            ME.attacks_with(SPECTER),
            at(ME, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(14),
            THIRD.life(18),
            ME.life(20),
        ]),
    Scenario::new("Scythe Specter spares the player who discarded the lesser mana value")
        .seats(3)
        .battlefield(P0, &[SPECTER])
        .hand(P1, &[THOPTER])
        .hand(P2, &[WATCHWOLF])
        .actions(&[
            ME.attacks_with(SPECTER),
            at(ME, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(16),
            THIRD.life(18),
        ]),
    Scenario::new("Scythe Specter passes over an opponent with an empty hand")
        .seats(3)
        .battlefield(P0, &[SPECTER])
        .hand(P2, &[BEARS])
        .actions(&[
            ME.attacks_with(SPECTER),
            at(ME, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(16),
            THIRD.life(18),
        ]),
];

const UNABLE: &[Scenario] = &[
    Scenario::new("Skullslither Worm gets two counters for the one opponent who can't discard")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[WORM])
        .hand(P2, &[BEARS])
        .actions(&[
            ME.casts(WORM),
            Resolve,
            Resolve,
            ME.counters(WORM, CounterKind::PlusOne, 2),
            THIRD.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Skullslither Worm gets two counters for each opponent who can't discard")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[WORM, BEARS])
        .actions(&[
            ME.casts(WORM),
            Resolve,
            Resolve,
            ME.counters(WORM, CounterKind::PlusOne, 4),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Skullslither Worm's counters for two opponents are put all at once")
        .interaction(&[SCALES])
        .seats(3)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SCALES])
        .hand(P0, &[WORM])
        .actions(&[
            ME.casts(WORM),
            Resolve,
            Resolve,
            ME.counters(WORM, CounterKind::PlusOne, 5),
        ]),
];

const FEWER: &[Scenario] = &[
    Scenario::new("Voice of Many counts only the opponents with fewer creatures than you")
        .seats(3)
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, BEARS])
        .hand(P0, &[VOICE])
        .library(P0, DECK)
        .battlefield(P1, &[BEARS, THOPTER])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(VOICE),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, FOREST, 1),
        ]),
    Scenario::new("Voice of Many draws nothing where nobody controls fewer creatures")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[VOICE])
        .library(P0, DECK)
        .battlefield(P1, &[BEARS, THOPTER])
        .actions(&[
            ME.casts(VOICE),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, FOREST, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEMPEST, DESTROYED),
    (DREDGE, DREDGED),
    (RICHES, DRAWN),
    (PIT, SACRIFICED),
    (SPECTER, DISCARDED),
    (WORM, UNABLE),
    (VOICE, FEWER),
];
