//! Collecting evidence as a trigger's event, as a ward cost, as a cost reduction's condition,
//! for an X the player chooses, and together with exiling the card that died
//! (see CR 701.59a).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::tokens::CLUE_TOKEN;
use crate::{names, props};

const EXAMINER: &str = names::EVIDENCE_EXAMINER;
const MONITOR: &str = names::SURVEILLANCE_MONITOR;
const FEROX: &str = names::AXEBANE_FEROX;
const BITE: &str = names::BITE_DOWN_ON_CRIME;
const INCINERATOR: &str = names::INCINERATOR_OF_THE_GUILTY;
const PHOENIX: &str = names::LAMPLIGHT_PHOENIX;
const BOLT: &str = names::LIGHTNING_BOLT;
const INSTINCT: &str = names::TRAITOROUS_INSTINCT;
const DJINN: &str = names::MAHAMOTI_DJINN;
const VANILLA: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const GREEN: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const REMOVAL: &str = props::REMOVAL.card;

/// "Whenever you collect evidence" sees evidence that an enters ability asked for.
pub const MONITORED: &[Scenario] = &[
    Scenario::new("Surveillance Monitor makes a Thopter for the evidence its entry collects")
        .interaction(&[DJINN])
        .hand(P0, &[MONITOR])
        .battlefield(P0, &[names::ISLAND; 4])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(MONITOR),
            Resolve,
            Resolve,
            ME.picks_up_to(DJINN),
            ME.has(Zone::Exile, DJINN, 1),
            Resolve,
            ME.controls("Thopter Token", 1),
        ]),
    // The end of the first pick declines, and nothing was collected.
    Scenario::new("Surveillance Monitor makes no Thopter when no evidence is collected")
        .interaction(&[DJINN])
        .hand(P0, &[MONITOR])
        .battlefield(P0, &[names::ISLAND; 4])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(MONITOR),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, DJINN, 1),
            ME.controls("Thopter Token", 0),
        ]),
];

/// Evidence collected to cast a spell triggers above the spell and resolves first.
pub const EXAMINED: &[Scenario] = &[
    Scenario::new("Evidence Examiner investigates for evidence collected to cast a spell")
        .interaction(&[BITE, DJINN])
        .hand(P0, &[BITE])
        .battlefield(P0, &[EXAMINER, names::FOREST, names::FOREST])
        .battlefield(P1, &[FLIER])
        .graveyard(P0, &[DJINN])
        .actions(&[
            Action::Cast {
                player: P0,
                card: BITE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.controls(CLUE_TOKEN, 1),
            THEM.controls(FLIER, 1),
            Resolve,
            THEM.controls(FLIER, 0),
            ME.pt(EXAMINER, 4, 2),
        ]),
    Scenario::new("Evidence Examiner collects evidence 4 at the beginning of combat")
        .interaction(&[DJINN])
        .battlefield(P0, &[EXAMINER])
        .graveyard(P0, &[DJINN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.picks_up_to(DJINN),
            ME.has(Zone::Exile, DJINN, 1),
            Resolve,
            ME.controls(CLUE_TOKEN, 1),
        ]),
];

/// "Ward—Collect evidence 4": the player whose spell targets it pays from their own graveyard,
/// or the spell is countered.
pub const WARD: &[Scenario] = &[
    Scenario::new("Axebane Ferox's ward is paid by collecting evidence 4")
        .interaction(&[DJINN])
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[FEROX])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.picks_up_to(DJINN),
            ME.has(Zone::Exile, DJINN, 1),
            Resolve,
            THEM.has(Zone::Hand, FEROX, 1),
        ]),
    Scenario::new("Axebane Ferox's ward counters a spell whose controller declines")
        .interaction(&[DJINN])
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[FEROX])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, DJINN, 1),
            ME.has(Zone::Graveyard, REMOVAL, 1),
            THEM.controls(FEROX, 1),
        ]),
    // Three mana value can't collect evidence 4, so nothing is asked (see CR 701.59b).
    Scenario::new("Axebane Ferox's ward counters a spell whose controller can't collect")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[FEROX])
        .graveyard(P0, &[FLIER])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.has(Zone::Graveyard, REMOVAL, 1),
            ME.has(Zone::Graveyard, FLIER, 1),
            THEM.controls(FEROX, 1),
        ]),
];

/// "This spell costs {2} less to cast if evidence was collected."
pub const REDUCED: &[Scenario] = &[
    Scenario::new("Bite Down on Crime costs {1}{G} when evidence is collected")
        .interaction(&[DJINN])
        .hand(P0, &[BITE])
        .battlefield(P0, &[VANILLA, names::FOREST, names::FOREST])
        .battlefield(P1, &[FLIER])
        .graveyard(P0, &[DJINN])
        .actions(&[
            Action::Cast {
                player: P0,
                card: BITE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(names::FOREST, 2),
            ME.has(Zone::Exile, DJINN, 1),
            Resolve,
            ME.pt(VANILLA, 4, 1),
            THEM.controls(FLIER, 0),
        ]),
    Scenario::new("Bite Down on Crime costs {3}{G} when no evidence is collected")
        .hand(P0, &[BITE])
        .battlefield(
            P0,
            &[
                VANILLA,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(BITE),
            ME.tapped(names::FOREST, 4),
            Resolve,
            THEM.controls(FLIER, 0),
        ]),
];

/// "You may collect evidence X. When you do, ... X damage to each creature and planeswalker
/// that player controls."
pub const INCINERATED: &[Scenario] = &[
    Scenario::new("Incinerator of the Guilty deals X damage to that player's permanents")
        .interaction(&[DJINN])
        .battlefield(P0, &[INCINERATOR, VANILLA])
        .battlefield(P1, &[VANILLA, GREEN, WALKER])
        .graveyard(P0, &[DJINN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INCINERATOR),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.x(3),
            ME.picks_up_to(DJINN),
            ME.has(Zone::Exile, DJINN, 1),
            Resolve,
            THEM.controls(VANILLA, 0),
            THEM.controls(GREEN, 0),
            THEM.controls(WALKER, 0),
            ME.controls(VANILLA, 1),
        ]),
    Scenario::new("Incinerator of the Guilty deals nothing when its controller declines")
        .interaction(&[DJINN])
        .battlefield(P0, &[INCINERATOR])
        .battlefield(P1, &[VANILLA])
        .graveyard(P0, &[DJINN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INCINERATOR),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, DJINN, 1),
            THEM.controls(VANILLA, 1),
        ]),
];

/// "You may exile it and collect evidence 4. If you do, return this card to the battlefield
/// tapped."
pub const RISEN: &[Scenario] = &[
    Scenario::new("Lamplight Phoenix returns tapped when evidence is collected")
        .interaction(&[BOLT, DJINN])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[PHOENIX, names::MOUNTAIN])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            Resolve,
            ME.picks_up_to(DJINN),
            ME.done_picking(),
            ME.has(Zone::Exile, DJINN, 1),
            ME.tapped(PHOENIX, 1),
        ]),
    Scenario::new("Lamplight Phoenix stays dead when its controller declines")
        .interaction(&[BOLT, DJINN])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[PHOENIX, names::MOUNTAIN])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, PHOENIX, 1),
            ME.has(Zone::Graveyard, DJINN, 1),
        ]),
    // The controller of the dies ability returns it, under their own control (CR 110.2a).
    Scenario::new("A stolen Lamplight Phoenix returns under the control of who stole it")
        .interaction(&[INSTINCT, BOLT, DJINN])
        .hand(P0, &[INSTINCT, BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .battlefield(P1, &[PHOENIX])
        .graveyard(P0, &[DJINN])
        .actions(&[
            ME.casts(INSTINCT),
            Resolve,
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            Resolve,
            ME.picks_up_to(DJINN),
            ME.done_picking(),
            ME.controls(PHOENIX, 1),
            THEM.controls(PHOENIX, 0),
        ]),
    // The Phoenix never counts toward its own 4.
    Scenario::new("Lamplight Phoenix asks nothing when the other cards can't reach 4")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[PHOENIX, names::MOUNTAIN])
        .graveyard(P0, &[FLIER])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, PHOENIX, 1),
            ME.has(Zone::Graveyard, FLIER, 1),
        ]),
];
