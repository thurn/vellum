//! What a player pays for the choices they announce as they cast a spell or activate an ability
//! ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as determined in rule
//! 601.2b), plus all additional costs and cost increases, and minus all cost reductions."
//! Escalate for the modes chosen, X life, a bestow cost that is not mana alone, an ability that
//! costs less on a condition, and convoke for spells cast from exile. And a triggered ability
//! that chooses more modes where its spell was kicked. And a Dragon card revealed from hand, or a
//! Dragon controlled as the spell becomes cast.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RESISTANCE: &str = names::COLLECTIVE_RESISTANCE;
const DEFILER: &str = names::DEPTH_DEFILER;
const PHOENIX: &str = names::DETECTIVES_PHOENIX;
const DELUGE: &str = names::TOXIC_DELUGE;
const KAMI: &str = names::KAMI_OF_JEALOUS_THIRST;
const THRASHER: &str = names::PARTY_THRASHER;
const ARTIFACT: &str = props::ARTIFACT.card;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OMNISCIENCE: &str = names::OMNISCIENCE;
const DJINN: &str = names::MAHAMOTI_DJINN;
const BOLT: &str = names::LIGHTNING_BOLT;
const INVOCATION: &str = names::FOUL_TONGUE_INVOCATION;
const DRAGON: &str = names::SHIVAN_DRAGON;
const CHANGELING: &str = names::MOTHDUST_CHANGELING;
/// It makes the Dragon token below.
const WHISPERER: &str = names::DRAGON_WHISPERER;
const DRAGON_TOKEN: &str = "Dragon Token";
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const AVALANCHE: &str = names::AVALANCHE;
const SILENCE: &str = names::SILENCE_THE_ECHO;
const VANILLA: &str = props::VANILLA.card;

const NO_SNOW_LANDS: &[Scenario] = &[Scenario::new("Avalanche for X of zero needs no snow lands")
    .hand(P0, &[AVALANCHE])
    .battlefield(P0, &[MOUNTAIN; 4])
    .actions(&[
        ME.casts(AVALANCHE),
        stack(1),
        Resolve,
        ME.has(Zone::Graveyard, AVALANCHE, 1),
    ])];

const ONLY_SACRIFICE: &[Scenario] =
    &[
        Scenario::new("Silence the Echo can target the creature it sacrifices")
            .hand(P0, &[SILENCE])
            .battlefield(P0, &[SWAMP, SWAMP, VANILLA])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(SILENCE),
                ME.targets(VANILLA),
                stack(1),
                ME.has(Zone::Graveyard, VANILLA, 1),
                Resolve,
                ME.has(Zone::Graveyard, SILENCE, 1),
                THEM.controls(CREATURE, 1),
            ]),
    ];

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

/// Player 0 casts Foul-Tongue Invocation and reveals a Dragon card.
const REVEALS: Action = cast(INVOCATION, FaceIx::FRONT, Castings::only(0));

/// Player 0 can cast Foul-Tongue Invocation, and player 1 has one creature to sacrifice.
const INVOKES: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[CREATURE]);

/// "As an additional cost to cast this spell, you may reveal a Dragon card from your hand", and "if
/// you revealed a Dragon card or controlled a Dragon as you cast this spell". The cost is optional
/// ([CR 118.8b]): "Some additional costs are optional."
///
/// [CR 118.8b]: https://yawgatog.com/resources/magic-rules/#R1188b
const REVEALED_OR_CONTROLLED: &[Scenario] = &[
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life for a Dragon card revealed from hand")
        .interaction(&[DRAGON])
        .hand(P0, &[INVOCATION, DRAGON])
        .actions(&[
            REVEALS,
            ME.targets_player(THEM),
            ME.has(Zone::Hand, DRAGON, 1),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.has(Zone::Hand, DRAGON, 1),
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation reveals one of two Dragon cards")
        .interaction(&[DRAGON, CHANGELING])
        .hand(P0, &[INVOCATION, DRAGON, SWAMP, CHANGELING])
        .actions(&[
            REVEALS,
            ME.targets_player(THEM),
            ME.picks(CHANGELING),
            Resolve,
            ME.has(Zone::Hand, DRAGON, 1),
            ME.has(Zone::Hand, CHANGELING, 1),
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains no life where the Dragon card is not revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[INVOCATION, DRAGON])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(20),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains no life with no Dragon at all")
        .hand(P0, &[INVOCATION, CREATURE])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(20),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life for a Dragon token its caster controls")
        .interaction(&[WHISPERER])
        .permanents(P0, &[Permanent::token(DRAGON_TOKEN)])
        .graveyard(P0, &[WHISPERER])
        .hand(P0, &[INVOCATION])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life for a changeling its caster controls")
        .interaction(&[CHANGELING])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, CHANGELING])
        .hand(P0, &[INVOCATION])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains no life for a Dragon the opponent controls")
        .interaction(&[DRAGON])
        .battlefield(P1, &[DRAGON])
        .hand(P0, &[INVOCATION])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, DRAGON, 1),
            ME.life(20),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life once for a Dragon revealed and one controlled")
        .interaction(&[DRAGON])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, DRAGON])
        .hand(P0, &[INVOCATION, DRAGON])
        .actions(&[
            REVEALS,
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life though its target has no creature")
        .interaction(&[DRAGON])
        .battlefield(P1, &[ARTIFACT])
        .hand(P0, &[INVOCATION, DRAGON])
        .actions(&[
            REVEALS,
            ME.targets_player(THEM),
            Resolve,
            THEM.controls(ARTIFACT, 1),
            ME.life(24),
        ]),
];

/// Control of a Dragon is asked once, as the spell becomes cast ([CR 601.2i]), which is after its
/// costs are paid: "Once the steps described in 601.2a–h are completed, effects that modify the
/// characteristics of the spell as it's cast are applied, then the spell becomes cast."
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
const DRAGON_AS_CAST: &[Scenario] = &[
    INVOKES
        .titled("Foul-Tongue Invocation gains 4 life though the Dragon died in response")
        .interaction(&[CHANGELING, BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, CHANGELING])
        .battlefield(P1, &[CREATURE, MOUNTAIN])
        .hand(P0, &[INVOCATION])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 0),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(24),
        ]),
    INVOKES
        .titled("Foul-Tongue Invocation gains no life for a Dragon sacrificed for its mana")
        .interaction(&[DRAGON, names::ASHNODS_ALTAR])
        .battlefield(P0, &[SWAMP, names::ASHNODS_ALTAR, DRAGON])
        .hand(P0, &[INVOCATION])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 1),
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.life(20),
        ]),
];

/// A copy has the payments of the spell it copies and was not itself cast ([CR 707.10]): "a copy
/// of a spell isn't cast".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const COPIED_INVOCATION: &[Scenario] = &[
    INVOKES
        .titled("A copy of Foul-Tongue Invocation gains 4 life for the Dragon card revealed")
        .interaction(&[DRAGON, names::FORK])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[INVOCATION, DRAGON, names::FORK])
        .actions(&[
            REVEALS,
            ME.targets_player(THEM),
            ME.casts(names::FORK),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(24),
            Resolve,
            ME.life(28),
        ]),
    INVOKES
        .titled("A copy of Foul-Tongue Invocation gains no life for a Dragon controlled")
        .interaction(&[DRAGON, names::FORK])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, DRAGON])
        .hand(P0, &[INVOCATION, names::FORK])
        .actions(&[
            ME.casts(INVOCATION),
            ME.targets_player(THEM),
            ME.casts(names::FORK),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(20),
            Resolve,
            ME.life(24),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AVALANCHE, NO_SNOW_LANDS),
    (SILENCE, ONLY_SACRIFICE),
    (RESISTANCE, ESCALATE),
    (RESISTANCE, ESCALATE_OF_A_FREE_SPELL),
    (DEFILER, BOTH_IF_KICKED),
    (DEFILER, BOTH_WITH_ONE_ILLEGAL),
    (PHOENIX, BESTOWED_FOR_EVIDENCE),
    (DELUGE, X_LIFE),
    (DELUGE, X_LIFE_OF_A_FREE_SPELL),
    (DELUGE, X_LIFE_BESIDE_A_PERMISSION),
    (DELUGE, X_LIFE_BESIDE_LIFE_FOR_MANA),
    (KAMI, LESS_ON_A_CONDITION),
    (THRASHER, CONVOKE_FROM_EXILE),
    (INVOCATION, REVEALED_OR_CONTROLLED),
    (INVOCATION, DRAGON_AS_CAST),
    (INVOCATION, COPIED_INVOCATION),
];
