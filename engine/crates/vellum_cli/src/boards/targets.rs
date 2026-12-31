//! Boards that choose targets, and the arrows drawn to them.

use vellum_card_names::names::{
    ADELINE_RESPLENDENT_CATHAR, ANIMATE_DEAD, CALMING_LICID, CHAMELEON_COLOSSUS, COUNTERSPELL, CRATERS_CLAWS,
    ELVISH_VISIONARY, FOREST, FORK, GRIZZLY_BEARS, ISLAND, JACE_THE_MIND_SCULPTOR,
    JACE_VRYNS_PRODIGY, JACE_WIELDER_OF_MYSTERIES, KAPPA_CANNONEER, LIGHTNING_BOLT, LLANOWAR_ELVES,
    MANA_CRYPT, MOUNTAIN, ORNITHOPTER, OUST, PLAINS, REPRIEVE, RUMBLING_BALOTH, SECRET_TUNNEL,
    SNAPCASTER_MAGE, STAFF_OF_THE_STORYTELLER, STOCK_UP, SWAMP, TEFERI_HERO_OF_DOMINARIA,
    TEFERI_TIME_RAVELER, THE_ONE_RING, THE_RISE_OF_SOZIN, THIRST_FOR_DISCOVERY, TORMODS_CRYPT,
    TRINKET_MAGE, WATCHWOLF,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_, choose};

/// Boards that choose targets, and the arrows drawn to them.
pub(super) const TARGETS: &[Scenario] = &[
    // The human's Calming Licid is an Aura on the opponent's creature, and they can pay to end
    // that effect by clicking it.
    Scenario::new("priority-end-effect")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[CALMING_LICID, PLAINS, PLAINS])
        .library(P0, LANDS)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, CALMING_LICID, 0),
            choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
        ]),
    // The human can cast Crater's Claws with X of 1 at any creature or player.
    Scenario::new("any-target")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(RUMBLING_BALOTH),
                Permanent::new(WATCHWOLF),
            ],
        )
        .hand(P0, &[CRATERS_CLAWS])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, Permanent::new(GRIZZLY_BEARS)])
        .library(P1, LANDS),
    // The opponent casts Lightning Bolt after the Ring's enter trigger has resolved.
    Scenario::new("player-protection")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_; 4])
        .hand(P0, &[THE_ONE_RING])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[Permanent::new(MOUNTAIN), Permanent::new(TRINKET_MAGE)],
        )
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, THE_ONE_RING),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P1, LIGHTNING_BOLT),
        ]),
    // Counterspell aimed at the human's Trinket Mage, which the human may save.
    Scenario::new("arrow-spell")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, ISLAND_, PLAINS_, PLAINS_, PLAINS_])
        .hand(P0, &[TRINKET_MAGE, REPRIEVE])
        .library(P0, &[MANA_CRYPT, ISLAND, PLAINS, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, ISLAND_])
        .hand(P1, &[COUNTERSPELL])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, TRINKET_MAGE),
            Action::cast(P1, COUNTERSPELL),
        ]),
    // The human's Oust aimed at the opponent's Trinket Mage, under the opponent's Counterspell
    // aimed at Oust, which the human may save: Oust's arrow still points to the battlefield
    // even though the stack itself needs no arrow between its two spells.
    Scenario::new("arrow-stacked")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[PLAINS_, PLAINS_, PLAINS_, ISLAND_])
        .hand(P0, &[OUST, REPRIEVE])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(TRINKET_MAGE),
                Permanent::new(SNAPCASTER_MAGE),
                ISLAND_,
                ISLAND_,
            ],
        )
        .hand(P1, &[COUNTERSPELL])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, OUST),
            choose(P0, DecisionKind::Target, TRINKET_MAGE),
            Action::cast(P1, COUNTERSPELL),
        ]),
    // The opponent's Jace, the Mind Sculptor returns their own Trinket Mage, beside it.
    Scenario::new("arrow-ability")
        .at(4, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(SNAPCASTER_MAGE), ISLAND_, ISLAND_, PLAINS_],
        )
        .hand(P0, &[THIRST_FOR_DISCOVERY])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(JACE_THE_MIND_SCULPTOR),
                Permanent::new(TRINKET_MAGE),
                ISLAND_,
                PLAINS_,
            ],
        )
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P1, JACE_THE_MIND_SCULPTOR, 2),
            choose(P1, DecisionKind::Target, TRINKET_MAGE),
        ]),
    // The opponent's Jace, Wielder of Mysteries has the human mill two.
    Scenario::new("arrow-player")
        .at(4, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[THIRST_FOR_DISCOVERY])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[Permanent::new(JACE_WIELDER_OF_MYSTERIES), ISLAND_, PLAINS_],
        )
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P1, JACE_WIELDER_OF_MYSTERIES, 1),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        ]),
    // The human's Jace, Wielder of Mysteries asks which player its +1 targets.
    Scenario::new("target-player")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(JACE_WIELDER_OF_MYSTERIES), ISLAND_, PLAINS_],
        )
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, JACE_WIELDER_OF_MYSTERIES, 1)]),
    // Teferi, Hero of Dominaria's −3 with a Snapcaster Mage on each side.
    Scenario::new("namesake-target")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(TEFERI_HERO_OF_DOMINARIA),
                Permanent::new(SNAPCASTER_MAGE),
                ISLAND_,
                PLAINS_,
            ],
        )
        .library(P0, LANDS)
        .permanents(P1, &[Permanent::new(SNAPCASTER_MAGE), ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, TEFERI_HERO_OF_DOMINARIA, 1)]),
    // Teferi, Time Raveler's −3 announces how many targets, up to one, with targets on both sides; the human then announces one.
    Scenario::new("target-up-to-one")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(TEFERI_TIME_RAVELER),
                Permanent::new(JACE_VRYNS_PRODIGY),
                ISLAND_,
                PLAINS_,
            ],
        )
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(STAFF_OF_THE_STORYTELLER),
                Permanent::new(SNAPCASTER_MAGE),
                ISLAND_,
            ],
        )
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, TEFERI_TIME_RAVELER, 2),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
        ]),
    // Oust with Jace, Vryn's Prodigy the only creature: its one legal target is the human's
    // own, which they are still asked to choose.
    Scenario::new("target-own")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(JACE_VRYNS_PRODIGY), PLAINS_, ISLAND_])
        .hand(P0, &[OUST])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, OUST)]),
    // Oust with the opponent's Kappa Cannoneer, which has ward, beside a creature without:
    // the human is asked "Are You Sure?" before Oust is aimed at the Cannoneer.
    Scenario::new("target-ward")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[PLAINS_, ISLAND_])
        .hand(P0, &[OUST])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(KAPPA_CANNONEER),
                Permanent::new(TRINKET_MAGE),
                ISLAND_,
            ],
        )
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, OUST)]),
    // Snapcaster Mage's trigger targets an instant or sorcery card in the human's graveyard,
    // of three beside a creature card it can't target.
    Scenario::new("target-graveyard")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[SNAPCASTER_MAGE])
        .graveyard(
            P0,
            &[COUNTERSPELL, TRINKET_MAGE, THIRST_FOR_DISCOVERY, STOCK_UP],
        )
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SNAPCASTER_MAGE)]),
    // Animate Dead aimed at Snapcaster Mage in the opponent's graveyard, which the opponent
    // exiles in response with Tormod's Crypt, so the spell's arrow ends and Animate Dead
    // finds no target. The land in hand keeps the human's priority after it.
    Scenario::new("arrow-target-leaves")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, PLAINS])
        .hand(P0, &[ANIMATE_DEAD, ISLAND])
        .library(P0, LANDS)
        .permanents(P1, &[Permanent::new(TORMODS_CRYPT), ISLAND_])
        .graveyard(P1, &[SNAPCASTER_MAGE])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, ANIMATE_DEAD),
            Action::activate(P1, TORMODS_CRYPT, 0),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // The opponent's Lightning Bolt aims at the human, who copies it with Fork and aims the
    // copy at the opponent: the copy is on the stack above the Bolt. A second Bolt and the
    // mana for it, and the fixture's full control, give the human priority there.
    Scenario::new("stack-copy")
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FORK, LIGHTNING_BOLT])
        .library(P0, LANDS)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, LIGHTNING_BOLT),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P0, FORK),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // Each target chosen leaves only what can stand beside it: a creature that shares a type
    // with it, or a card that keeps the total within X.
    Scenario::new("targets-sharing-a-type")
        .battlefield(
            P0,
            &[
                SECRET_TUNNEL,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                LLANOWAR_ELVES,
                ELVISH_VISIONARY,
                GRIZZLY_BEARS,
                WATCHWOLF,
                CHAMELEON_COLOSSUS,
            ],
        )
        .battlefield(P1, &[ADELINE_RESPLENDENT_CATHAR])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, SECRET_TUNNEL, 2)]),
    Scenario::new("targets-with-a-total")
        .permanents(P0, &[Permanent::new(THE_RISE_OF_SOZIN).transformed()])
        .battlefield(P0, &[SWAMP; 2])
        .graveyard(
            P1,
            &[
                ORNITHOPTER,
                GRIZZLY_BEARS,
                WATCHWOLF,
                CHAMELEON_COLOSSUS,
                ADELINE_RESPLENDENT_CATHAR,
            ],
        )
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, "Fire Lord Sozin"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::CombatDamage,
            },
            Action::Resolve,
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 5 }),
        ]),
];
