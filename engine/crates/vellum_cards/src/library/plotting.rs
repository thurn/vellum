//! Cards that become plotted other than by plotting them from a hand, abilities that trigger as a
//! card becomes plotted ([CR 702.170c]), and a change to what plotting costs.
//!
//! [CR 702.170c]: https://yawgatog.com/resources/magic-rules/#R702170c

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// "When this card becomes plotted, it deals 2 damage to any target." Plot {3}{R}.
const SHARPSHOOTER: &str = names::LONGHORN_SHARPSHOOTER;
/// "When this card becomes plotted, target creature gets +3/+2 and gains trample until end of
/// turn." Plot {1}{G}.
const ALOE: &str = names::ALOE_ALCHEMIST;
/// "Spells you cast from your graveyard or from exile cost {2} less to cast. Plotting cards from
/// your hand costs {2} less."
const DOC: &str = names::DOC_AURLOCK_GRIZZLED_GENIUS;
/// "The top card of your library has plot. The plot cost is equal to its mana cost. You may plot
/// nonland cards from the top of your library."
const FBLTHP: &str = names::FBLTHP_LOST_ON_THE_RANGE;
/// "Whenever you cast a multicolored instant or sorcery spell from your hand, exile that spell
/// instead of putting it into your graveyard as it resolves. If you do, it becomes plotted."
const LILAH: &str = names::LILAH_UNDEFEATED_SLICKSHOT;
/// "Whenever you cast an instant spell from your hand, it gains rebound."
const PAKPATIQ: &str = names::OJER_PAKPATIQ_DEEPEST_EPOCH;
/// Plot {1}{R}.
const SHOW_OFF: &str = names::SLICKSHOT_SHOW_OFF;
/// Flashback {4}{R}, a red instant that deals 2 damage to any target.
const FLASHBACK: &str = names::FIREBOLT;
/// {R}{W}: 3 damage to any target, and its caster gains 3 life.
const HELIX: &str = names::LIGHTNING_HELIX;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
/// {1}{G}, a 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
const VANILLA: &str = props::VANILLA.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// Whether P0 may cast `card` from exile now.
const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

const BECOMES_PLOTTED: &[Scenario] =
    &[
        Scenario::new("Longhorn Sharpshooter deals 2 damage from exile as it is plotted")
            .battlefield(P0, &[MOUNTAIN; 4])
            .hand(P0, &[SHARPSHOOTER, ISLAND])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.activates(SHARPSHOOTER, 1),
                ME.targets_player(THEM),
                // Plotting used no stack: the trigger alone is on it.
                stack(1),
                ME.has(Zone::Exile, SHARPSHOOTER, 1),
                Resolve,
                THEM.life(18),
                castable(SHARPSHOOTER, false),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(SHARPSHOOTER),
                Resolve,
                ME.controls(SHARPSHOOTER, 1),
                // Cast and not plotted, it deals no more.
                THEM.life(18),
            ]),
    ];

const PUMPS: &[Scenario] = &[
    Scenario::new("Aloe Alchemist gives a creature +3/+2 and trample as it is plotted")
        .battlefield(P0, &[FOREST, FOREST, BEARS])
        .hand(P0, &[ALOE, ISLAND])
        .battlefield(P1, &[VANILLA])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(ALOE, 1),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 4),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            THEM.life(15),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(BEARS, 2, 2),
        ]),
    // CR 603.3d: "If a choice is required when the triggered ability goes on the stack but no
    // legal choices can be made for it, ... the ability is simply removed from the stack."
    Scenario::new("Aloe Alchemist is plotted with no creature to target")
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[ALOE, ISLAND])
        .actions(&[
            ME.activates(ALOE, 1),
            stack(0),
            ME.has(Zone::Exile, ALOE, 1),
        ]),
];

const PLOTS_FOR_LESS: &[Scenario] = &[
    Scenario::new("Doc Aurlock takes {2} off the {3}{R} that plotting a card from a hand costs")
        .interaction(&[SHARPSHOOTER])
        .battlefield(P0, &[DOC, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHARPSHOOTER, ISLAND])
        .actions(&[
            ME.activates(SHARPSHOOTER, 1),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, SHARPSHOOTER, 1),
            ME.tapped(MOUNTAIN, 2),
        ]),
    // "Effects that reduce a cost by an amount of generic mana affect only the generic mana
    // component of that cost." (CR 118.7a)
    Scenario::new("Doc Aurlock leaves the {R} of a plot cost of {1}{R}")
        .interaction(&[SHOW_OFF])
        .battlefield(P0, &[DOC, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOW_OFF, ISLAND])
        .actions(&[
            ME.activates(SHOW_OFF, 1),
            ME.has(Zone::Exile, SHOW_OFF, 1),
            ME.tapped(MOUNTAIN, 1),
        ]),
    Scenario::new("Doc Aurlock takes {2} off a spell cast from a graveyard")
        .interaction(&[FLASHBACK])
        .battlefield(P0, &[DOC, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[FLASHBACK])
        .hand(P0, &[ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: FLASHBACK,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.tapped(MOUNTAIN, 3),
        ]),
    Scenario::new("Doc Aurlock takes nothing off a plot cost paid for the top of a library")
        .interaction(&[FBLTHP, SHOW_OFF])
        .battlefield(P0, &[DOC, FBLTHP, MOUNTAIN])
        .hand(P0, &[ISLAND])
        .library(P0, &[SHOW_OFF, ISLAND])
        .actions(&[ME.can_activate(SHOW_OFF, false)]),
];

const PLOTS_FROM_LIBRARY: &[Scenario] = &[
    Scenario::new("Fblthp plots the top card of a library for its mana cost")
        .hand(P0, &[ISLAND])
        .permanents(
            P0,
            &[
                // Tapped, so that nothing asks whether it attacks on the way to the next turn.
                Permanent::new(FBLTHP).tapped(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .library(P0, &[BEARS, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.plots_top(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.tapped(FOREST, 2),
            castable(BEARS, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // "If the top card of your library normally has plot, you may plot that card using its own
    // plot cost or the plot cost given to it by Fblthp." Its own ability triggers either way.
    Scenario::new("Fblthp lets a card on top of a library be plotted for its own plot cost")
        .interaction(&[SHARPSHOOTER])
        .battlefield(P0, &[FBLTHP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[SHARPSHOOTER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SHARPSHOOTER, 1),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, SHARPSHOOTER, 1),
            THEM.life(18),
        ]),
    Scenario::new("Fblthp plots Longhorn Sharpshooter for its mana cost, and it triggers")
        .interaction(&[SHARPSHOOTER])
        .battlefield(P0, &[FBLTHP, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[SHARPSHOOTER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.plots_top(SHARPSHOOTER),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, SHARPSHOOTER, 1),
            THEM.life(18),
        ]),
];

/// Lilah, tapped so that nothing asks whether she attacks on the way to the next turn, and the
/// lands that pay for Lightning Helix.
const WITH_HELIX: &[Permanent] = &[
    Permanent::new(LILAH).tapped(),
    Permanent::new(MOUNTAIN),
    Permanent::new(PLAINS),
];
/// Of Lilah's two triggers, the one that plots goes on the stack first.
const PLOT_FIRST: Action = puts(LILAH, 1);

/// P0 puts this trigger of `card` on the stack next.
const fn puts(card: &'static str, ability: u8) -> Action {
    ME.answers(DecisionKind::TriggerOrder, Pick::Trigger { card, ability })
}

const PLOTTED_AS_RESOLVED: &[Scenario] = &[
    Scenario::new("Lilah plots a multicolored instant cast from a hand as it resolves")
        .interaction(&[HELIX])
        .permanents(P0, WITH_HELIX)
        .hand(P0, &[HELIX, ISLAND])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            PLOT_FIRST,
            Resolve,
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, HELIX, 1),
            castable(HELIX, false),
            advance_to(3, TurnStep::PrecombatMain),
            // Cast from exile, it triggers nothing but prowess and goes to the graveyard.
            ME.casts(HELIX),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, HELIX, 1),
        ]),
    Scenario::new("Lilah leaves a spell of one color for the graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[LILAH, MOUNTAIN])
        .hand(P0, &[BOLT, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    // "If a spell is countered or it never resolves, Lilah, Undefeated Slickshot will not exile
    // it."
    Scenario::new("a countered spell that Lilah would plot goes to the graveyard")
        .interaction(&[HELIX])
        .battlefield(P0, &[LILAH, MOUNTAIN, PLAINS])
        .hand(P0, &[HELIX, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            PLOT_FIRST,
            Resolve,
            Resolve,
            ME.passes(),
            // It resolves at once, since P0 can only pass.
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, HELIX, 1),
            ME.has(Zone::Exile, HELIX, 0),
        ]),
    // CR 616.1: "the affected object’s controller ... chooses one to apply".
    WITH_REBOUND
        .titled("a spell given rebound is plotted if its controller chooses that")
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            PLOT_FIRST,
            puts(PAKPATIQ, 0),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.picks(LILAH),
            ME.has(Zone::Exile, HELIX, 1),
            advance_to(3, TurnStep::PrecombatMain),
            castable(HELIX, true),
        ]),
    WITH_REBOUND
        .titled("a spell given rebound is not plotted if its controller chooses rebound")
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            PLOT_FIRST,
            puts(PAKPATIQ, 0),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.picks(HELIX),
            ME.has(Zone::Exile, HELIX, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, HELIX),
            ME.targets_player(THEM),
            // Prowess, then the spell.
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, HELIX, 1),
        ]),
];

/// Lilah beside Ojer Pakpatiq, who gives the instant rebound.
const WITH_REBOUND: Scenario = Scenario::setup()
    .interaction(&[HELIX, PAKPATIQ])
    .permanents(
        P0,
        &[
            Permanent::new(LILAH).tapped(),
            Permanent::new(PAKPATIQ).tapped(),
            Permanent::new(MOUNTAIN),
            Permanent::new(PLAINS),
        ],
    )
    .hand(P0, &[HELIX, ISLAND])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHARPSHOOTER, BECOMES_PLOTTED),
    (ALOE, PUMPS),
    (DOC, PLOTS_FOR_LESS),
    (FBLTHP, PLOTS_FROM_LIBRARY),
    (LILAH, PLOTTED_AS_RESOLVED),
];
