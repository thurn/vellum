//! What a player pays for the choices they announce as they cast a spell or activate an ability
//! ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as determined in rule
//! 601.2b), plus all additional costs and cost increases, and minus all cost reductions."
//! Escalate for the modes chosen, paid with mana, discarded cards or tapped creatures, X life, a bestow cost that is not mana alone, an ability that
//! costs less on a condition, and convoke for spells cast from exile. And a triggered ability
//! that chooses more modes where its spell was kicked.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RESISTANCE: &str = names::COLLECTIVE_RESISTANCE;
const DEFILER: &str = names::DEPTH_DEFILER;
const PHOENIX: &str = names::DETECTIVES_PHOENIX;
const DELUGE: &str = names::TOXIC_DELUGE;
const KAMI: &str = names::KAMI_OF_JEALOUS_THIRST;
const THRASHER: &str = names::PARTY_THRASHER;
const BRUTALITY: &str = names::COLLECTIVE_BRUTALITY;
const EFFORT: &str = names::COLLECTIVE_EFFORT;
const ELVES: &str = names::LLANOWAR_ELVES;
const REASON: &str = names::ABANDON_REASON;
const ARTIFACT: &str = props::ARTIFACT.card;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OMNISCIENCE: &str = names::OMNISCIENCE;
const DJINN: &str = names::MAHAMOTI_DJINN;
const BOLT: &str = names::LIGHTNING_BOLT;

/// The mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// No more modes.
const NO_MORE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

/// P0 casts `card`'s face `face` with `costs`.
const fn cast(card: &'static str, face: FaceIx, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face,
        costs,
    }
}

/// Escalate ([CR 702.120a](https://yawgatog.com/resources/magic-rules/#R702120a)): "For each mode
/// you choose beyond the first as you cast this spell, you pay an additional [cost]."
const ESCALATE: &[Scenario] = &[
    Scenario::new("Collective Resistance pays {G} for each mode beyond the first")
        .interaction(&[OMNISCIENCE])
        .hand(P0, &[RESISTANCE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                CREATURE,
            ],
        )
        .battlefield(P1, &[ARTIFACT, OMNISCIENCE])
        .actions(&[
            ME.casts(RESISTANCE),
            mode(0),
            mode(1),
            mode(2),
            ME.tapped(names::FOREST, 4),
            Resolve,
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Graveyard, OMNISCIENCE, 1),
        ]),
    Scenario::new("Collective Resistance with one mode costs no more than its mana cost")
        .hand(P0, &[RESISTANCE])
        .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST, CREATURE])
        .battlefield(P1, &[ARTIFACT])
        .actions(&[
            ME.casts(RESISTANCE),
            mode(0),
            NO_MORE,
            ME.tapped(names::FOREST, 2),
            Resolve,
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
        ]),
    // With two lands, a second mode can't be paid for, so none is asked for.
    Scenario::new("A caster who can't pay escalate chooses one mode")
        .hand(P0, &[RESISTANCE])
        .battlefield(P0, &[names::FOREST, names::FOREST, CREATURE])
        .battlefield(P1, &[ARTIFACT])
        .actions(&[
            ME.casts(RESISTANCE),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
        ]),
    // A copy isn't cast, so it pays nothing for the two modes it has.
    Scenario::new("A copy of Collective Resistance has its modes and pays no escalate")
        .interaction(&[names::FORK])
        .hand(P0, &[RESISTANCE, names::FORK])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                CREATURE,
            ],
        )
        .battlefield(P1, &[ARTIFACT])
        .actions(&[
            ME.casts(RESISTANCE),
            mode(0),
            mode(2),
            ME.casts(names::FORK),
            Resolve,
            stack(2),
        ]),
];

/// "If an effect allows you to cast Collective Resistance without paying its mana cost, you'll
/// still have to pay the escalate costs if you choose more than one mode."
const ESCALATE_OF_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Collective Resistance cast for free pays for its second mode")
            .interaction(&[OMNISCIENCE])
            .hand(P0, &[RESISTANCE])
            .battlefield(P0, &[OMNISCIENCE, names::FOREST, CREATURE])
            .battlefield(P1, &[ARTIFACT])
            .actions(&[
                cast(RESISTANCE, FaceIx::FRONT, Castings::FREE),
                mode(0),
                mode(2),
                ME.tapped(names::FOREST, 1),
                Resolve,
                THEM.has(Zone::Graveyard, ARTIFACT, 1),
            ]),
    ];

/// "Escalate—Discard a card.": one card for each mode beyond the first, all at once.
const ESCALATE_BY_DISCARDING: &[Scenario] = &[
    Scenario::new("Collective Brutality with three modes discards two cards")
        .interaction(&[BOLT])
        .hand(
            P0,
            &[BRUTALITY, names::ISLAND, names::FOREST, names::PLAINS],
        )
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(0),
            mode(1),
            mode(2),
            ME.picks(names::ISLAND),
            ME.picks(names::FOREST),
            ME.has(Zone::Hand, names::PLAINS, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Collective Brutality with one mode discards nothing")
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(2),
            NO_MORE,
            stack(1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    // The spell itself is on the stack, so it can't be the card discarded.
    Scenario::new("Collective Brutality with no other card in hand chooses one mode")
        .hand(P0, &[BRUTALITY])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            ME.deciding(DecisionKind::Mode, 3),
            mode(1),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    Scenario::new("Collective Brutality with one other card in hand chooses two modes at most")
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            stack(1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
        ]),
    // The madness ability triggers during the payment, and waits above the spell.
    Scenario::new("A card with madness discarded for escalate is offered above the spell")
        .interaction(&[REASON])
        .hand(P0, &[BRUTALITY, REASON])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            stack(2),
            ME.has(Zone::Exile, REASON, 1),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, REASON, 1),
            THEM.life(18),
        ]),
    Scenario::new("Collective Brutality follows its other mode when its creature is gone")
        .interaction(&[BOLT])
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[CREATURE, names::MOUNTAIN])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            THEM.casts(BOLT),
            THEM.targets(CREATURE),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
            ME.life(22),
        ]),
    // A copy isn't cast, so it discards nothing for the two modes it has.
    Scenario::new("A copy of Collective Brutality has its modes and discards nothing")
        .interaction(&[names::FORK])
        .hand(P0, &[BRUTALITY, names::FORK, names::ISLAND, names::FOREST])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            NO_MORE,
            ME.picks(names::ISLAND),
            ME.casts(names::FORK),
            Resolve,
            stack(2),
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
];

/// "If an effect allows you to cast a spell that has escalate without paying its mana cost, you
/// pay escalate costs for that spell if you choose more than one mode."
const ESCALATE_BY_DISCARDING_FOR_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Collective Brutality cast for free discards for its second mode")
            .interaction(&[OMNISCIENCE])
            .hand(P0, &[BRUTALITY, names::ISLAND])
            .battlefield(P0, &[OMNISCIENCE])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                cast(BRUTALITY, FaceIx::FRONT, Castings::FREE),
                mode(1),
                mode(2),
                ME.has(Zone::Graveyard, names::ISLAND, 1),
                Resolve,
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.life(18),
            ]),
    ];

/// "Escalate—Tap an untapped creature you control.": "You can tap any untapped creature you
/// control to pay the escalate cost, including one you haven't controlled continuously since the
/// beginning of the turn."
const ESCALATE_BY_TAPPING: &[Scenario] = &[
    Scenario::new("Collective Effort with three modes taps two creatures")
        .interaction(&[DJINN, OMNISCIENCE])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(P0, &[Permanent::new(CREATURE).sick(); 2])
        .battlefield(P1, &[DJINN, OMNISCIENCE])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            mode(1),
            mode(2),
            ME.targets_player(ME),
            ME.tapped(CREATURE, 2),
            ME.tapped(names::PLAINS, 3),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
            THEM.has(Zone::Graveyard, OMNISCIENCE, 1),
            ME.pt(CREATURE, 3, 3),
        ]),
    Scenario::new("Collective Effort with no untapped creature chooses one mode")
        .interaction(&[DJINN])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(P0, &[Permanent::new(CREATURE).tapped()])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    // The only creature makes the third mana, so none is left to tap for a second mode.
    Scenario::new("A creature tapped for mana can't also be tapped for escalate")
        .interaction(&[DJINN, ELVES])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, ELVES])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    Scenario::new("A creature that makes mana pays it while another is tapped for escalate")
        .interaction(&[DJINN, ELVES])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, ELVES, CREATURE])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            mode(2),
            ME.targets_player(ME),
            ME.tapped(ELVES, 1),
            ME.tapped(CREATURE, 1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
            ME.pt(CREATURE, 3, 3),
        ]),
];

/// "If an effect allows you to cast a spell that has escalate without paying its mana cost, you
/// pay escalate costs for that spell if you choose more than one mode."
const ESCALATE_BY_TAPPING_FOR_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Collective Effort cast for free taps a creature for its second mode")
            .interaction(&[OMNISCIENCE, DJINN])
            .hand(P0, &[EFFORT])
            .battlefield(P0, &[OMNISCIENCE, CREATURE])
            .battlefield(P1, &[DJINN])
            .actions(&[
                cast(EFFORT, FaceIx::FRONT, Castings::FREE),
                mode(0),
                mode(2),
                ME.targets_player(ME),
                ME.tapped(CREATURE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.pt(CREATURE, 3, 3),
            ]),
    ];

/// Convoke is paid with the mana, before escalate, so it leaves a creature for each extra mode.
const CONVOKE_LEAVES_A_CREATURE_FOR_ESCALATE: &[Scenario] =
    &[
        Scenario::new("Convoke for Collective Effort leaves a creature to tap for escalate")
            .interaction(&[EFFORT, DJINN])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[THRASHER, CREATURE, names::PLAINS, names::PLAINS])
            .battlefield(P1, &[DJINN])
            .hand(P0, &[names::ISLAND])
            .library(P0, &[names::ISLAND, EFFORT, names::ISLAND])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.picks(EFFORT),
                ME.casts(EFFORT),
                mode(0),
                mode(2),
                ME.targets_player(ME),
                ME.tapped(THRASHER, 1),
                ME.tapped(CREATURE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.pt(CREATURE, 3, 3),
            ]),
    ];

/// "When you cast this spell, choose one. If it was kicked, choose both instead."
const BOTH_IF_KICKED: &[Scenario] = &[
    Scenario::new("Depth Defiler cast without its kicker chooses one mode")
        .hand(P0, &[DEFILER])
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(DEFILER),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            stack(2),
            Resolve,
            THEM.has(Zone::Hand, CREATURE, 1),
            Resolve,
            ME.controls(DEFILER, 1),
        ]),
    Scenario::new("Depth Defiler kicked chooses both modes without being asked")
        .hand(P0, &[DEFILER])
        .battlefield(P0, &KICKED_LANDS)
        .battlefield(P1, &[CREATURE])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            KICKED,
            ME.targets_player(ME),
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.has(Zone::Hand, names::FOREST, 1),
            THEM.has(Zone::Hand, CREATURE, 1),
            Resolve,
            ME.controls(DEFILER, 1),
        ]),
    // What was paid for the spell is remembered once the spell has left the stack.
    Scenario::new("Depth Defiler countered in response still follows both modes")
        .hand(P0, &[DEFILER])
        .battlefield(P0, &KICKED_LANDS)
        .battlefield(P1, &[CREATURE, names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            KICKED,
            ME.targets_player(ME),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, DEFILER, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            THEM.has(Zone::Hand, CREATURE, 1),
        ]),
];

/// The other half of "choose both instead" (see [CR 603.3d]): with no creature to target, one of
/// the two modes can't be chosen, so the ability "is simply removed from the stack."
///
/// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
const BOTH_WITH_ONE_ILLEGAL: &[Scenario] =
    &[
        Scenario::new(
            "Depth Defiler kicked with no creature to target has no ability on the stack",
        )
        .hand(P0, &[DEFILER])
        .battlefield(P0, &KICKED_LANDS)
        .actions(&[KICKED, stack(1), Resolve, ME.controls(DEFILER, 1)]),
    ];

const KICKED_LANDS: [&str; 6] = [
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::WASTES,
];
const KICKED: Action = cast(DEFILER, FaceIx::FRONT, Castings::only(0));

/// "Bestow—{R}, Collect evidence 6." and "You may cast this card from your graveyard using its
/// bestow ability."
const BESTOWED_FOR_EVIDENCE: &[Scenario] = &[
    Scenario::new("Detective's Phoenix is bestowed from the graveyard by collecting evidence")
        .interaction(&[DJINN])
        .graveyard(P0, &[PHOENIX, DJINN])
        .battlefield(P0, &[names::MOUNTAIN, CREATURE])
        .actions(&[
            cast(PHOENIX, FaceIx::BESTOWED, Castings::only(0)),
            Resolve,
            ME.has(Zone::Exile, DJINN, 1),
            ME.tapped(names::MOUNTAIN, 1),
            ME.creature(PHOENIX, false),
            ME.pt(CREATURE, 4, 4),
        ]),
    Scenario::new("Detective's Phoenix is bestowed from the hand by collecting evidence")
        .interaction(&[DJINN])
        .hand(P0, &[PHOENIX])
        .graveyard(P0, &[DJINN])
        .battlefield(P0, &[names::MOUNTAIN, CREATURE])
        .actions(&[
            cast(PHOENIX, FaceIx::BESTOWED, Castings::only(0)),
            Resolve,
            ME.has(Zone::Exile, DJINN, 1),
            ME.pt(CREATURE, 4, 4),
        ]),
    // The Phoenix leaves the graveyard for the stack first, so it can't be its own evidence:
    // the priority offers the pass and the land alone (see CR 701.59b).
    Scenario::new("Detective's Phoenix with too little other evidence can't be bestowed")
        .interaction(&[names::DIVINATION])
        .hand(P0, &[names::ISLAND])
        .graveyard(P0, &[PHOENIX, names::DIVINATION])
        .battlefield(P0, &[names::MOUNTAIN, CREATURE])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// "As an additional cost to cast this spell, pay X life."
const X_LIFE: &[Scenario] = &[
    Scenario::new("Toxic Deluge pays X life and gives creatures -X/-X")
        .hand(P0, &[DELUGE])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(DELUGE),
            ME.x(2),
            ME.life(18),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    Scenario::new("Toxic Deluge for 0 life leaves creatures as they are")
        .hand(P0, &[DELUGE])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(DELUGE),
            ME.x(0),
            ME.life(20),
            Resolve,
            THEM.pt(CREATURE, 2, 2),
        ]),
    // X life and the life of a land's mana ability together are at most the caster's life.
    Scenario::new("Toxic Deluge leaves the life its lands take out of X")
        .interaction(&[names::MANA_CONFLUENCE])
        .hand(P0, &[DELUGE])
        .life(P0, 3)
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::MANA_CONFLUENCE])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(DELUGE),
            ME.deciding(DecisionKind::X, 3),
            ME.x(1),
            ME.life(1),
            Resolve,
            THEM.pt(CREATURE, 1, 1),
        ]),
];

/// X life and the life a permission to cast from a graveyard asks for ("by paying 1 life in
/// addition to their other costs") together are at most the caster's life (see CR 118.3).
const X_LIFE_BESIDE_A_PERMISSION: &[Scenario] = &[
    Scenario::new(
        "Toxic Deluge cast through Festival of Embers leaves the Festival's life out of X",
    )
    .interaction(&[names::FESTIVAL_OF_EMBERS])
    .graveyard(P0, &[DELUGE])
    .life(P0, 3)
    .battlefield(
        P0,
        &[
            names::FESTIVAL_OF_EMBERS,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .battlefield(P1, &[CREATURE])
    .actions(&[
        ME.casts(DELUGE),
        ME.deciding(DecisionKind::X, 3),
        ME.x(1),
        ME.life(1),
        Resolve,
        THEM.pt(CREATURE, 1, 1),
    ]),
    // The life a land takes for its mana counts too: 4 life pay 1 for the Festival, 1 for the
    // Confluence and at most 2 for X.
    Scenario::new("The Festival's life and a land's are both left out of X")
        .interaction(&[names::FESTIVAL_OF_EMBERS, names::MANA_CONFLUENCE])
        .graveyard(P0, &[DELUGE])
        .life(P0, 4)
        .battlefield(
            P0,
            &[
                names::FESTIVAL_OF_EMBERS,
                names::SWAMP,
                names::SWAMP,
                names::MANA_CONFLUENCE,
            ],
        )
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(DELUGE),
            ME.deciding(DecisionKind::X, 3),
            ME.x(1),
            ME.life(1),
        ]),
    // The priority offers the pass and the land in hand alone.
    Scenario::new("A spell the Festival's life and a land's can't both be paid for isn't offered")
        .interaction(&[names::FESTIVAL_OF_EMBERS, names::MANA_CONFLUENCE, BOLT])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[names::ISLAND])
        .life(P0, 1)
        .battlefield(P0, &[names::FESTIVAL_OF_EMBERS, names::MANA_CONFLUENCE])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// X life and the life paid for {B} ("For each {B} in a cost, you may pay 2 life rather than pay
/// that mana.") are at most the caster's life: without black mana, 5 life pay 2 for the {B} and
/// at most 3 for X.
const X_LIFE_BESIDE_LIFE_FOR_MANA: &[Scenario] =
    &[
        Scenario::new("Toxic Deluge under K'rrik leaves the life its {B} takes out of X")
            .interaction(&[names::KRRIK_SON_OF_YAWGMOTH])
            .hand(P0, &[DELUGE])
            .life(P0, 5)
            .battlefield(
                P0,
                &[names::KRRIK_SON_OF_YAWGMOTH, names::ISLAND, names::ISLAND],
            )
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(DELUGE),
                ME.deciding(DecisionKind::X, 4),
                ME.x(1),
                ME.life(2),
                // K'rrik gets a +1/+1 counter for the black spell first.
                Resolve,
                Resolve,
                THEM.pt(CREATURE, 1, 1),
            ]),
    ];

/// "If you cast Toxic Deluge without paying its mana cost, you'll still choose a value for X and
/// pay X life."
const X_LIFE_OF_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Toxic Deluge cast for free still pays X life")
            .interaction(&[OMNISCIENCE])
            .hand(P0, &[DELUGE])
            .battlefield(P0, &[OMNISCIENCE])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                cast(DELUGE, FaceIx::FRONT, Castings::FREE),
                ME.x(2),
                ME.life(18),
                Resolve,
                THEM.has(Zone::Graveyard, CREATURE, 1),
            ]),
    ];

/// "This ability costs {4}{B} less to activate if you've drawn three or more cards this turn."
const LESS_ON_A_CONDITION: &[Scenario] = &[
    Scenario::new("Kami of Jealous Thirst drains for nothing after three cards were drawn")
        .interaction(&[names::ANCESTRAL_RECALL])
        .hand(P0, &[names::ANCESTRAL_RECALL])
        .battlefield(P0, &[KAMI, names::ISLAND])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.can_activate(KAMI, false),
            ME.casts(names::ANCESTRAL_RECALL),
            ME.targets_player(ME),
            Resolve,
            ME.activates(KAMI, 0),
            Resolve,
            THEM.life(18),
            ME.life(22),
            ME.can_activate(KAMI, false),
        ]),
    Scenario::new("Kami of Jealous Thirst costs its full price before three cards were drawn")
        .battlefield(
            P0,
            &[
                KAMI,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            ME.activates(KAMI, 0),
            ME.tapped(names::SWAMP, 5),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
];

/// "Noncreature spells you cast from exile have convoke."
const CONVOKE_FROM_EXILE: &[Scenario] = &[
    // The Thrasher is red, so tapping it pays for {R}.
    Scenario::new("Party Thrasher gives a noncreature spell cast from exile convoke")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[THRASHER])
        .hand(P0, &[names::ISLAND])
        .library(P0, &[names::ISLAND, BOLT, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.picks(BOLT),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(THRASHER, 1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Party Thrasher gives a spell cast from the hand no convoke")
        .interaction(&[BOLT])
        .battlefield(P0, &[THRASHER])
        .hand(P0, &[BOLT, names::ISLAND])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RESISTANCE, ESCALATE),
    (RESISTANCE, ESCALATE_OF_A_FREE_SPELL),
    (BRUTALITY, ESCALATE_BY_DISCARDING),
    (BRUTALITY, ESCALATE_BY_DISCARDING_FOR_A_FREE_SPELL),
    (EFFORT, ESCALATE_BY_TAPPING),
    (EFFORT, ESCALATE_BY_TAPPING_FOR_A_FREE_SPELL),
    (THRASHER, CONVOKE_LEAVES_A_CREATURE_FOR_ESCALATE),
    (DEFILER, BOTH_IF_KICKED),
    (DEFILER, BOTH_WITH_ONE_ILLEGAL),
    (PHOENIX, BESTOWED_FOR_EVIDENCE),
    (DELUGE, X_LIFE),
    (DELUGE, X_LIFE_OF_A_FREE_SPELL),
    (DELUGE, X_LIFE_BESIDE_A_PERMISSION),
    (DELUGE, X_LIFE_BESIDE_LIFE_FOR_MANA),
    (KAMI, LESS_ON_A_CONDITION),
    (THRASHER, CONVOKE_FROM_EXILE),
];
