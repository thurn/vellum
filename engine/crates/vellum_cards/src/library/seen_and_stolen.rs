//! Cards of another player that an Equipment's trigger looks at, exiles face down and lets its
//! controller play for as long as they remain exiled: with Dream-Thief's Bandana. Who may look
//! at them is in `tests::face_down`, because the oracles compare no knowledge.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const BANDANA: &str = names::DREAM_THIEFS_BANDANA;
const GONTI: &str = names::GONTI_CANNY_ACQUISITOR;
/// An enchantment that takes control of a creature.
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
/// The position of "Equip {1}" among the abilities of the Bandana.
const EQUIP: u8 = 1;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
/// A creature with the mana cost {2}{C}.
const RESHAPER: &str = names::MATTER_RESHAPER;
/// A sorcery that destroys an artifact.
const VANDALBLAST: &str = names::VANDALBLAST;
const STEAL: &str = names::STEAL_ARTIFACT;
/// A sorcery that exiles a creature.
const EDICT: &str = names::ANGELIC_EDICT;
/// A creature with double strike.
const ACE: &str = names::FENCING_ACE;
const BOLT: &str = names::LIGHTNING_BOLT;
const GIANT: &str = names::HILL_GIANT;
/// "Whenever an Equipment you control enters, you may attach it to target creature you control."
const AID: &str = names::SIGARDAS_AID;
/// The third player.
const OTHER: Player = Player(P2);

/// Player 0 can equip Bears with the Bandana and has three Swamps left.
const EQUIPPED: Scenario = Scenario::setup()
    .battlefield(P0, &[BANDANA, BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
    .library(P0, &[SWAMP; 3]);

const fn may_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Exile,
        card,
        available,
    })
}

/// "Look at the top card of their library, then exile it face down. For as long as it remains
/// exiled, you may play it, and mana of any type can be spent to cast that spell."
///
/// Mana of any type pays {C} too ([CR 609.4b]). The permission is an effect of the ability that
/// resolved, so it depends neither on the Bandana nor on who controls it ([CR 611.2a]), and it is
/// about one object: a card that left exile and came back is another ([CR 400.7]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
pub const PLAYED_WHILE_EXILED: &[Scenario] = &[
    EQUIPPED
        .titled("Dream-Thief's Bandana's controller casts the exiled creature with black mana")
        .library(P1, &[ELK, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            THEM.library_top(&[PLAINS]),
            may_cast(ME, ELK, false),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ELK),
            ME.tapped(SWAMP, 3),
            Resolve,
            ME.controls(ELK, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    EQUIPPED
        .titled("Dream-Thief's Bandana's controller plays the exiled land as their land")
        .library(P1, &[ISLAND, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    EQUIPPED
        .titled("Black mana pays {C} for a card exiled with Dream-Thief's Bandana")
        .interaction(&[RESHAPER])
        .library(P1, &[RESHAPER, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(RESHAPER),
            ME.tapped(SWAMP, 4),
            Resolve,
            ME.controls(RESHAPER, 1),
        ]),
    EQUIPPED
        .titled("A card exiled with Dream-Thief's Bandana is castable after the Bandana is gone")
        .interaction(&[VANDALBLAST])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[VANDALBLAST])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(VANDALBLAST),
            Resolve,
            ME.controls(BANDANA, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    EQUIPPED
        .titled("A player who takes Dream-Thief's Bandana can't cast the card exiled before")
        .interaction(&[STEAL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[STEAL])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(BANDANA, 1),
            may_cast(THEM, ELK, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    EQUIPPED
        .titled("A card cast with Dream-Thief's Bandana and exiled again can't be cast again")
        .interaction(&[EDICT])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[EDICT])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ELK),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(EDICT),
            THEM.targets(ELK),
            Resolve,
            THEM.has(Zone::Exile, ELK, 1),
            advance_to(3, TurnStep::PrecombatMain),
            may_cast(ME, ELK, false),
        ]),
    Scenario::new("A double striker with Dream-Thief's Bandana finds the library empty next")
        .interaction(&[ACE])
        .battlefield(P0, &[BANDANA, ACE, SWAMP, SWAMP, SWAMP])
        .library(P1, &[ELK])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ACE),
            advance_to(1, TurnStep::FirstStrikeDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Library, 0),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
        ]),
];

const TWO_VICTIMS: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, AID, GIANT])
    .battlefield(
        P0,
        &[
            BANDANA, AID, BEARS, GIANT, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
        ],
    )
    .hand(P0, &[BANDANA])
    .library(P1, &[ELK, PLAINS])
    .library(P2, &[ISLAND, PLAINS]);

/// "To a player" and "their library" are the one player who was dealt the damage, for each of two
/// players hit at once. When the owner of an exiled card leaves, the card leaves too
/// ([CR 800.4a]): "When a player leaves the game, all objects (see rule 109) owned by that player
/// leave the game".
///
/// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
pub const SEVERAL_VICTIMS: &[Scenario] = &[
    TWO_VICTIMS
        .titled("Two Dream-Thief's Bandanas exile a card of each of two players hit at once")
        .actions(HIT_BOTH_THEN_PLAY),
    TWO_VICTIMS
        .titled("A card exiled with Dream-Thief's Bandana leaves the game with its owner")
        .interaction(&[ADELINE, URZA, REKI, AID, GIANT, BOLT])
        .life(P1, 5)
        .hand(P0, &[BANDANA, BOLT])
        .battlefield(
            P0,
            &[
                BANDANA,
                AID,
                BEARS,
                GIANT,
                SWAMP,
                SWAMP,
                SWAMP,
                names::MOUNTAIN,
            ],
        )
        .actions(HIT_BOTH_THEN_OWNER_LEAVES),
];

const HIT_BOTH_THEN_PLAY: &[Action] = &[
    ME.activates(BANDANA, EQUIP),
    ME.targets(BEARS),
    Resolve,
    ME.casts(BANDANA),
    Resolve,
    ME.targets(GIANT),
    Resolve,
    ME.yes(),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    attacks(ME, THEM),
    ME.attacks_with(GIANT),
    attacks(ME, OTHER),
    ME.chooses(DecisionKind::TriggerOrder, BANDANA),
    stack(2),
    Resolve,
    Resolve,
    THEM.has(Zone::Exile, ELK, 1),
    OTHER.has(Zone::Exile, ISLAND, 1),
    advance_to(1, TurnStep::PostcombatMain),
    ME.casts(ELK),
    Resolve,
    ME.plays(ISLAND),
    ME.controls(ELK, 1),
    ME.controls(ISLAND, 1),
];

const HIT_BOTH_THEN_OWNER_LEAVES: &[Action] = &[
    ME.activates(BANDANA, EQUIP),
    ME.targets(BEARS),
    Resolve,
    ME.casts(BANDANA),
    Resolve,
    ME.targets(GIANT),
    Resolve,
    ME.yes(),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    attacks(ME, THEM),
    ME.attacks_with(GIANT),
    attacks(ME, OTHER),
    // Lightning Bolt can be cast in each step before damage.
    advance_to(1, TurnStep::DeclareBlockers),
    ME.passes(),
    ME.chooses(DecisionKind::TriggerOrder, BANDANA),
    Resolve,
    Resolve,
    advance_to(1, TurnStep::PostcombatMain),
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    may_cast(ME, ELK, false),
    ME.plays(ISLAND),
    ME.controls(ISLAND, 1),
];

/// Gonti, Canny Acquisitor: grouped combat damage trigger per damaged player, and {1} less to
/// cast spells you cast but don't own, wherever cast.
///
/// Two creatures hitting the same player trigger Gonti only once ([CR 603.2c]), while two
/// creatures hitting different players trigger it once per player. The {1} discount applies only
/// while Gonti is under the caster's control and only to spells the caster doesn't own
/// ([CR 108.3]), while the exile permission outlives Gonti and does not transfer if Gonti changes
/// controllers ([CR 611.2a]).
///
/// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
pub const GONTI_THEFT: &[Scenario] = &[
    Scenario::new("Two creatures trigger Gonti once and Gonti discounts the exiled spell by {1}")
        .battlefield(P0, &[GONTI, BEARS, SWAMP])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GONTI),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            THEM.library_top(&[PLAINS]),
            advance_to(1, TurnStep::PostcombatMain),
            // Elk costs {1}{W}, discounted by {1} to {W} and paid with one Swamp.
            ME.casts(ELK),
            ME.tapped(SWAMP, 1),
            Resolve,
            ME.controls(ELK, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Gonti does not discount a spell its controller owns")
        .battlefield(P0, &[GONTI, SWAMP, names::FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BEARS),
            ME.tapped(names::FOREST, 1),
            ME.tapped(SWAMP, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Gonti discounts a spell exiled by Dream-Thief's Bandana too")
        .interaction(&[BANDANA])
        .battlefield(P0, &[GONTI, BANDANA, BEARS, SWAMP, SWAMP])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            ME.activates(BANDANA, EQUIP),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            // Both Bandana and Gonti trigger; Bandana exiles Elk, Gonti exiles Plains.
            ME.chooses(DecisionKind::TriggerOrder, BANDANA),
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            advance_to(1, TurnStep::PostcombatMain),
            // Equip {1} used one Swamp; Elk ({1}{W}) is discounted to {W} and uses the second.
            ME.casts(ELK),
            ME.tapped(SWAMP, 2),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    Scenario::new(
        "A card exiled with Gonti is still castable after Gonti leaves, without discount",
    )
    .interaction(&[EDICT, RESHAPER])
    .battlefield(P0, &[GONTI, SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .hand(P1, &[EDICT])
    .library(P0, &[SWAMP; 3])
    .library(P1, &[RESHAPER, PLAINS, PLAINS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(GONTI),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(EDICT),
        Resolve,
        ME.controls(GONTI, 0),
        advance_to(3, TurnStep::PrecombatMain),
        // Matter Reshaper costs {2}{C} with no discount now; black mana still pays {C}.
        ME.casts(RESHAPER),
        ME.tapped(SWAMP, 3),
        Resolve,
        ME.controls(RESHAPER, 1),
    ]),
    Scenario::new("Taking control of Gonti does not transfer permission to cast exiled cards")
        .interaction(&[CONTROL_MAGIC])
        .battlefield(P0, &[GONTI, SWAMP, SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CONTROL_MAGIC])
        .library(P0, &[SWAMP; 3])
        .library(P1, &[ELK, PLAINS, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GONTI),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CONTROL_MAGIC),
            Resolve,
            THEM.controls(GONTI, 1),
            may_cast(THEM, ELK, false),
            advance_to(3, TurnStep::PrecombatMain),
            // Gonti is now controlled by P1, so P0 pays the full {1}{W} with 2 Swamps.
            ME.casts(ELK),
            ME.tapped(SWAMP, 2),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    POD.titled("Gonti triggers once per player when creatures hit two opponents at once")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[GONTI, BEARS, SWAMP])
        .library(P1, &[ELK, PLAINS])
        .library(P2, &[ISLAND, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GONTI),
            attacks(ME, THEM),
            ME.attacks_with(BEARS),
            attacks(ME, OTHER),
            ME.chooses(DecisionKind::TriggerOrder, GONTI),
            stack(2),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, ELK, 1),
            OTHER.has(Zone::Exile, ISLAND, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ELK),
            ME.tapped(SWAMP, 1),
            Resolve,
            ME.plays(ISLAND),
            ME.controls(ELK, 1),
            ME.controls(ISLAND, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANDANA, PLAYED_WHILE_EXILED),
    (BANDANA, SEVERAL_VICTIMS),
    (GONTI, GONTI_THEFT),
];
