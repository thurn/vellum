//! Permanents that enter changed, creatures shuffled into a library instead of entering or instead of
//! being dealt damage, and a turn in which nobody loses life or the game: Displaced Dinosaurs, Don't
//! Blink, Weeping Angel and Everybody Lives!.

use vellum_card::{FaceIx, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{Action, GameFormat, ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DINOSAURS: &str = names::DISPLACED_DINOSAURS;
const BLINK: &str = names::DONT_BLINK;
const ANGEL: &str = names::WEEPING_ANGEL;
const LIVES: &str = names::EVERYBODY_LIVES;

const RING: &str = names::SOL_RING;
const INSPECTOR: &str = names::THRABEN_INSPECTOR;
const CLUE: &str = "Clue Token";
const CONSULS: &str = names::AUTHORITY_OF_THE_CONSULS;
const PRIEST: &str = names::CONTAINMENT_PRIEST;
const WISP: &str = names::FLICKERWISP;
const MOONLIGHT: &str = names::HALLOWED_MOONLIGHT;
const GRIFFIN: &str = names::MISTHOLLOW_GRIFFIN;
const GIANT: &str = names::BONECRUSHER_GIANT;
const WALL: &str = names::WALL_OF_OMENS;
const MANIAC: &str = names::LABORATORY_MANIAC;
const DIVINATION: &str = names::DIVINATION;
const NIGHTHAWK: &str = names::VAMPIRE_NIGHTHAWK;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// "Check the characteristics of the permanent as it would exist on the battlefield, taking into
/// account replacement effects that have already modified how it enters the battlefield"
/// ([CR 614.12]): the ruling on Displaced Dinosaurs says that the permanent enters as a creature and
/// doesn't become one after it entered.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
const DINOSAURS_SCENARIOS: &[Scenario] = &[
    Scenario::new("An artifact enters as a 7/7 Dinosaur beside Displaced Dinosaurs")
        .interaction(&[RING])
        .battlefield(P0, &[DINOSAURS, MOUNTAIN])
        .battlefield(P1, &[RING])
        .hand(P0, &[RING])
        .actions(&[
            ME.casts(RING),
            Resolve,
            ME.pt(RING, 7, 7),
            ME.has_subtype(RING, Subtype::Dinosaur, true),
            THEM.creature(RING, false),
        ]),
    Scenario::new("An artifact token enters as a 7/7 Dinosaur beside Displaced Dinosaurs")
        .interaction(&[INSPECTOR])
        .battlefield(P0, &[DINOSAURS, PLAINS])
        .hand(P0, &[INSPECTOR])
        .actions(&[
            ME.casts(INSPECTOR),
            Resolve,
            ME.pt(INSPECTOR, 1, 2),
            Resolve,
            ME.token_pt(CLUE, 7, 7),
        ]),
    Scenario::new(
        "An artifact that enters as a creature enters tapped for Authority of the Consuls",
    )
    .interaction(&[CONSULS, RING])
    .battlefield(P0, &[DINOSAURS, MOUNTAIN])
    .battlefield(P1, &[CONSULS])
    .hand(P0, &[RING])
    .actions(&[
        ME.casts(RING),
        Resolve,
        ME.tapped(RING, 1),
        Resolve,
        THEM.life(21),
    ]),
    Scenario::new("An artifact that would return as a creature is exiled by Containment Priest")
        .interaction(&[PRIEST, WISP, RING])
        .permanents(
            P0,
            &[
                Permanent::new(DINOSAURS).sick(),
                Permanent::new(RING).tapped(),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .battlefield(P1, &[PRIEST])
        .hand(P0, &[WISP])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(WISP),
            Resolve,
            ME.targets(RING),
            Resolve,
            ME.has(Zone::Exile, RING, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(RING, 0),
            ME.has(Zone::Exile, RING, 1),
        ]),
];

/// A creature that Flickerwisp exiled waits for the end step, with Don't Blink to cast before.
const BLINKED: Scenario = Scenario::new("blinked")
    .interaction(&[WISP])
    .battlefield(
        P0,
        &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, PLAINS, PLAINS],
    )
    .battlefield(P1, &[BEARS])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND]);

/// "Effects that use the word 'instead' are replacement effects." ([CR 614.1a]) A creature that
/// returns from exile and one that was cast from there are shuffled away. One cast from a hand
/// enters. Where another effect would exile the creature instead, its owner chooses which applies
/// (see CR 616.1).
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
const BLINK_SCENARIOS: &[Scenario] = &[
    BLINKED
        .titled("Don't Blink shuffles a creature that returns from exile into its owner's library")
        .hand(P0, &[WISP, BLINK])
        .actions(&[
            ME.casts(WISP),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.casts(BLINK),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 0),
            THEM.has(Zone::Library, BEARS, 1),
        ]),
    BLINKED
        .titled("The owner of a creature chooses between Don't Blink and Hallowed Moonlight")
        .interaction(&[WISP, MOONLIGHT])
        .hand(P0, &[WISP, BLINK, MOONLIGHT])
        .actions(&[
            ME.casts(WISP),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.casts(BLINK),
            Resolve,
            ME.casts(MOONLIGHT),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.picks(MOONLIGHT),
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("Don't Blink shuffles a creature cast from exile and lets one from a hand enter")
        .interaction(&[GRIFFIN])
        .battlefield(P0, &[ISLAND; 8])
        .hand(P0, &[BLINK, VANILLA])
        .exile(P0, &[GRIFFIN])
        .actions(&[
            ME.casts(BLINK),
            Resolve,
            ME.casts(GRIFFIN),
            Resolve,
            ME.controls(GRIFFIN, 0),
            ME.has(Zone::Library, GRIFFIN, 1),
        ]),
    Scenario::new(
        "The owner of a commander that Don't Blink would shuffle may have it in the command zone",
    )
    .interaction(&[WISP, ADELINE])
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND])
    .battlefield(P1, &[BEARS])
    .battlefield(P2, &[BEARS])
    .command_zone(P0, &[ADELINE])
    .commander(P1, BEARS)
    .command_zone(P2, &[ADELINE])
    .hand(P0, &[WISP, BLINK])
    .library(P1, &[ISLAND, ISLAND])
    .library(P2, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(BLINK),
        Resolve,
        ME.casts(WISP),
        Resolve,
        ME.targets(BEARS),
        Resolve,
        THEM.no(),
        advance_to(1, TurnStep::End),
        Resolve,
        THEM.yes(),
        THEM.has(Zone::Command, BEARS, 1),
        THEM.controls(BEARS, 0),
    ]),
];

/// Weeping Angel's controller attacks with it.
const ATTACK: Scenario = Scenario::new("attack")
    .battlefield(P0, &[ANGEL])
    .library(P1, &[]);
const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const AFTER: Action = advance_to(1, TurnStep::EndOfCombat);

/// "Some prevention effects also include an additional effect" ([CR 615.5]). Damage that can't be
/// prevented is dealt, and the creature is shuffled away all the same ([CR 615.12]): "any additional
/// effects they have will take place."
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
const ANGEL_SCENARIOS: &[Scenario] = &[
    ATTACK
        .titled("A creature that blocks Weeping Angel is shuffled into its owner's library")
        .battlefield(P1, &[BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ANGEL),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            AFTER,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Library, BEARS, 1),
            ME.pt(ANGEL, 2, 2),
            ME.controls(ANGEL, 1),
        ]),
    ATTACK
        .titled("Weeping Angel shuffles away a creature whose damage can't be prevented")
        .interaction(&[GIANT, WALL])
        .battlefield(P0, &[ANGEL, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALL])
        .hand(P0, &[GIANT])
        .actions(&[
            ME.casts_face(GIANT, FaceIx::BACK),
            ME.targets_player(THEM),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ANGEL),
            THEM.chooses(DecisionKind::Blocker, WALL),
            AFTER,
            THEM.controls(WALL, 0),
            THEM.has(Zone::Library, WALL, 1),
        ]),
    ATTACK
        .titled("Weeping Angel deals its combat damage to a player")
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ANGEL),
            AFTER,
            THEM.life(18),
        ]),
    ATTACK
        .titled("The owner of a commander that Weeping Angel would shuffle may have it in the command zone")
        .interaction(&[ADELINE])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P1, &[BEARS])
        .command_zone(P0, &[ADELINE])
        .commander(P1, BEARS)
        .command_zone(P2, &[ADELINE])
        .library(P1, &[ISLAND])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ANGEL),
            ME.answers(
                DecisionKind::AttackTarget,
                vellum_scenario::Pick::Player { player: P1 },
            ),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.yes(),
            THEM.has(Zone::Command, BEARS, 1),
        ]),
];

/// "If an effect says that a player can't lose life ... a cost that involves having that player pay
/// life can't be paid" ([CR 119.8]). Damage causes no loss of life, but lifelink still gives some, and
/// no player loses or wins.
///
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
const LIVES_SCENARIOS: &[Scenario] = &[
    Scenario::new("Everybody Lives! stops the loss of life but not the life gained")
        .interaction(&[NIGHTHAWK])
        .battlefield(P0, &[NIGHTHAWK, PLAINS, PLAINS])
        .hand(P0, &[LIVES])
        .life(P1, 1)
        .actions(&[
            ME.casts(LIVES),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(NIGHTHAWK),
            AFTER,
            THEM.life(1),
            ME.life(22),
        ]),
    Scenario::new("Nobody wins or loses for drawing from an empty library after Everybody Lives!")
        .interaction(&[MANIAC, DIVINATION])
        .battlefield(P0, &[MANIAC, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[LIVES, DIVINATION])
        .library(P0, &[])
        .actions(&[
            ME.casts(LIVES),
            Resolve,
            ME.casts(DIVINATION),
            Resolve,
            stack(0),
            ME.life(20),
            THEM.life(20),
        ]),
    Scenario::new("A player dealt lethal combat damage after Everybody Lives! keeps their life")
        .seats(3)
        .battlefield(P0, &[BEARS, PLAINS, PLAINS])
        .hand(P0, &[LIVES])
        .life(P2, 1)
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(LIVES),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.answers(
                DecisionKind::AttackTarget,
                vellum_scenario::Pick::Player { player: P2 },
            ),
            AFTER,
            Player(P2).life(1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DINOSAURS, DINOSAURS_SCENARIOS),
    (BLINK, BLINK_SCENARIOS),
    (ANGEL, ANGEL_SCENARIOS),
    (LIVES, LIVES_SCENARIOS),
];
