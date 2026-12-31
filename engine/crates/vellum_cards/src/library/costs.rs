//! Costs ([CR 118](https://yawgatog.com/resources/magic-rules/#R118)) paid to cast a spell,
//! activate an ability, or carry out an instruction during resolution.

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

mod convoke;
mod cost_slots;
mod evidence_kinds;
mod evidence_rules;
mod evidence_strive;
mod exact_total;
mod half_up;
mod less_for_each;
mod mana_spent;
mod taken;
mod target_life;
mod unless_tap;
mod waterbend;
mod what_paid;
pub use convoke::{CONVOKE, CONVOKED, COUNTED, DELVE_AND_CONVOKE};
pub use cost_slots::{EQUIP_QUALITY, KICKER_SACRIFICE, TOP_X};
pub use evidence_kinds::{EXAMINED, INCINERATED, MONITORED, REDUCED, RISEN, WARD};
pub use evidence_rules::{EXILED_WITH, FOR_MANA, INSTEAD, NAMED, OF_TARGETS};
pub use evidence_strive::{EVIDENCE, STRIVE};
pub use exact_total::EXILE_TOTAL_X;
pub use half_up::HALF_UP;
pub use mana_spent::{
    ABILITY_MANA, EXILE_GRANTER, RANDOM_DISCARD, SPENT_ON_COUNTERED, SPENT_TARGET, TAP_X,
};
pub use taken::{
    EXERT_COST, EXILE_X, MANA_FOR_ABILITIES, SACRIFICE_ANY_NUMBER, SACRIFICED_KIND,
    SEARCH_BY_SACRIFICED,
};
pub use waterbend::{
    ACTIVATED, FIXED, OPTIONAL, REPLACED, UNLESS_WATERBEND, WARD_WATERBEND, WATERBEND_INSTEAD,
    WATERBEND_X, X,
};

const THIRST: &str = names::THIRST_FOR_DISCOVERY;

const fn count(zone: Zone, card: Option<&'static str>, count: u8) -> Action {
    Action::assert(Assertion::Count {
        player: P0,
        zone,
        card,
        count,
    })
}

/// A cost that is an action is the player's to pay with the card they choose
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "The action [do
/// something] is a cost, paid when the spell or ability resolves." With two basic land cards
/// in hand, a yes is followed by which of them to discard, and the other effect, the discard
/// of two cards, does not happen.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A discard paid as a cost is of the card its player chooses")
            .permanents(P0, &[Permanent::new(names::ISLAND); 3])
            .hand(P0, &[THIRST])
            .library(
                P0,
                &[
                    names::PLAINS,
                    names::ISLAND,
                    props::ARTIFACT.card,
                    names::ISLAND,
                ],
            )
            .library(P1, &[names::ISLAND])
            .actions(&[
                Action::cast(P0, THIRST),
                Action::Resolve,
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::assert(Assertion::Decision {
                    player: P0,
                    kind: DecisionKind::ChooseObject,
                    candidates: 2,
                }),
                Action::choose(P0, DecisionKind::ChooseObject, names::ISLAND),
                count(Zone::Graveyard, Some(names::ISLAND), 1),
                count(Zone::Hand, Some(names::PLAINS), 1),
                count(Zone::Hand, None, 2),
            ]),
    ];

/// The discard happens during casting. [CR 601.2h] "The player pays the total cost."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub const DISCARD_TO_CAST: &[Scenario] =
    &[
        Scenario::new("discarding a card pays for drawing two cards")
            .battlefield(P0, &[names::MOUNTAIN; 2])
            .hand(P0, &[names::THRILL_OF_POSSIBILITY, names::SWAMP])
            .library(P0, &[names::ISLAND; 3])
            .actions(&[
                ME.casts(names::THRILL_OF_POSSIBILITY),
                ME.has(Zone::Graveyard, names::SWAMP, 1),
                ME.has(Zone::Hand, names::SWAMP, 0),
                Resolve,
                ME.has(Zone::Hand, names::ISLAND, 2),
            ]),
    ];

/// The sacrifice happens during casting. [CR 601.2h] "The player pays the total cost."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub const SACRIFICE_TO_CAST: &[Scenario] =
    &[
        Scenario::new("sacrificing a creature pays for drawing two cards")
            .battlefield(P0, &[names::SWAMP, props::VANILLA.card])
            .hand(P0, &[names::VILLAGE_RITES])
            .library(P0, &[names::ISLAND; 3])
            .actions(&[
                ME.casts(names::VILLAGE_RITES),
                ME.has(Zone::Graveyard, props::VANILLA.card, 1),
                ME.controls(props::VANILLA.card, 0),
                Resolve,
                ME.has(Zone::Hand, names::ISLAND, 2),
            ]),
    ];

/// Craft ([CR 702.167a]): "It means “[Cost], Exile this permanent, Exile [materials] from among
/// permanents you control and/or cards in your graveyard: Return this card to the battlefield
/// transformed under its owner’s control. Activate only as a sorcery.”" Tithing Blade exiles a
/// creature card from its controller's graveyard and returns as Consuming Sepulcher.
///
/// [CR 702.167a]: https://yawgatog.com/resources/magic-rules/#R702167a
pub const CRAFT: &[Scenario] =
    &[
        Scenario::new("Tithing Blade crafts with a creature card from the graveyard")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[names::TITHING_BLADE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
            )
            .graveyard(P0, &[CREATURE])
            .actions(&[
                ME.activates(names::TITHING_BLADE, 1),
                stack(1),
                ME.has(Zone::Exile, CREATURE, 1),
                ME.has(Zone::Exile, names::TITHING_BLADE, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.has(Zone::Exile, CREATURE, 1),
            ]),
    ];

const SEPULCHER: &str = "Consuming Sepulcher";
const SWAMP: &str = names::SWAMP;

const RANGER: &str = names::QUIRION_RANGER;
const CREATURE: &str = props::VANILLA.card;

/// See [CR 602.5]: "A player can't begin to activate an ability that's prohibited from
/// being activated." A restriction to one activation each turn allows another activation
/// on the opponent's turn, even though the permanent never left the battlefield.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
pub const ONCE_EACH_TURN: &[Scenario] =
    &[Scenario::new("A new turn allows another untap activation")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(RANGER).tapped(),
                Permanent::new(CREATURE).tapped(),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
            ],
        )
        .actions(&[
            ME.activates(RANGER, 0),
            ME.targets(CREATURE),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.tapped(CREATURE, 0),
            ME.tapped(RANGER, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.activates(RANGER, 0),
            ME.targets(RANGER),
            ME.has(Zone::Hand, names::FOREST, 2),
            ME.tapped(RANGER, 0),
        ])];

const ROD: &str = names::CRYSTAL_ROD;
/// A blue spell: a 2/1 creature for {1}{U}.
const BLUE: &str = props::VANILLA.card;

/// Mana an effect offers to take as it resolves ([CR 118.12]): "[A player] may [do
/// something]. If [that player] [does, doesn't, or can't], [effect]." Crystal Rod's player is
/// asked whether to pay {1} and gains 1 life only on a yes, paying by tapping a land in the
/// middle of the resolution ([CR 608.2g]): "If an effect gives a player the option to pay
/// mana, they may activate mana abilities before taking that action." A player without the
/// mana is not asked at all ([CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully." The payer is the Rod's controller, whoever cast the
/// blue spell.
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub const MAY_PAY: &[Scenario] = &[
    Scenario::new("Mana an effect offers is paid by tapping a land as it resolves")
        .battlefield(P0, &[ROD, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[BLUE])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BLUE),
            ME.deciding(DecisionKind::YesNo, 2),
            ME.yes(),
            Resolve,
            ME.life(21),
            ME.tapped(names::ISLAND, 3),
            ME.controls(BLUE, 1),
        ]),
    Scenario::new("Mana an effect offers can be declined")
        .battlefield(P0, &[ROD, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[BLUE])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BLUE),
            ME.no(),
            Resolve,
            ME.life(20),
            ME.tapped(names::ISLAND, 2),
            ME.controls(BLUE, 1),
        ]),
    Scenario::new("A player without the mana an effect offers is not asked")
        .battlefield(P0, &[ROD, names::ISLAND, names::ISLAND])
        .hand(P0, &[BLUE])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BLUE),
            Resolve,
            ME.life(20),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.controls(BLUE, 1),
        ]),
    Scenario::new("The controller of the effect pays when an opponent casts the spell")
        .battlefield(P0, &[ROD, names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[BLUE])
        .library(P0, &[names::PLAINS])
        .library(P1, &[names::PLAINS])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BLUE),
            ME.deciding(DecisionKind::YesNo, 2),
            ME.yes(),
            Resolve,
            ME.life(21),
            THEM.life(20),
            ME.tapped(names::ISLAND, 1),
            THEM.controls(BLUE, 1),
        ]),
];

const HERALD: &str = names::IT_THAT_HERALDS_THE_END;
const ENDLESS: &str = names::ENDLESS_ONE;

/// The announced X counts toward mana value on the stack (see [CR 202.3e]):
/// "X is treated as the number chosen for it while the object is on the stack."
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
pub const X_MANA_VALUE_DISCOUNT: &[Scenario] = &[
    Scenario::new("An announced X of seven qualifies for a spell cost reduction")
        .interaction(&[ENDLESS])
        .battlefield(
            P0,
            &[
                HERALD,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[ENDLESS])
        .actions(&[
            ME.casts(ENDLESS),
            ME.x(7),
            Resolve,
            ME.counters(ENDLESS, CounterKind::PlusOne, 7),
            ME.pt(ENDLESS, 8, 8),
        ]),
    Scenario::new("Two mana value discounts make X payable beyond a gap")
        .interaction(&[ENDLESS])
        .battlefield(
            P0,
            &[
                HERALD,
                HERALD,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[ENDLESS])
        .actions(&[
            ME.pt(HERALD, 3, 3),
            ME.casts(ENDLESS),
            ME.x(7),
            Resolve,
            ME.counters(ENDLESS, CounterKind::PlusOne, 7),
            ME.pt(ENDLESS, 9, 9),
        ]),
    Scenario::new("A Herald leaves an opponent's spell at its full cost")
        .interaction(&[ENDLESS])
        .battlefield(P0, &[names::ISLAND; 7])
        .battlefield(P1, &[HERALD])
        .hand(P0, &[ENDLESS])
        .actions(&[
            ME.casts(ENDLESS),
            ME.x(7),
            ME.tapped(names::ISLAND, 7),
            Resolve,
            ME.pt(ENDLESS, 7, 7),
        ]),
];

const FLUTE: &str = names::DISRUPTOR_FLUTE;
const FORCE: &str = names::FORCE_OF_WILL;
const BAUBLE: &str = names::MISHRAS_BAUBLE;

/// A tax on the named spell is added to its alternative cost (see [CR 601.2f]):
/// "The total cost is the mana cost or alternative cost (as determined in rule 601.2b),
/// plus all additional costs and cost increases, and minus all cost reductions."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const NAMED_SPELL_COSTS: &[Scenario] = &[
    Scenario::new("Naming Force of Will adds three mana to its alternative cost")
        .interaction(&[FORCE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[names::PLAINS])
        .hand(P0, &[FLUTE, FORCE, props::UNTARGETED_SPELL.card])
        .hand(P1, &[props::ARTIFACT.card, names::PLAINS])
        .actions(&[
            THEM.passes(),
            ME.casts(FLUTE),
            Resolve,
            ME.names(FORCE),
            THEM.casts(props::ARTIFACT.card),
            Action::Cast {
                player: P0,
                card: FORCE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(names::ISLAND, 5),
            ME.life(19),
            ME.has(Zone::Exile, props::UNTARGETED_SPELL.card, 1),
            THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
        ]),
    Scenario::new(
        "The chosen spell costs three more and its abilities are stopped for both players",
    )
    .interaction(&[BAUBLE])
    .battlefield(P0, &[names::ISLAND, names::ISLAND, BAUBLE])
    .battlefield(P1, &[names::ISLAND; 3])
    .hand(P0, &[FLUTE, props::COLORLESS_CREATURE.card, names::ISLAND])
    .hand(P1, &[BAUBLE])
    .library(P1, &[names::ISLAND])
    .actions(&[
        ME.casts(FLUTE),
        Resolve,
        ME.names(BAUBLE),
        // Pass, play the Island, or cast Ornithopter. Bauble cannot be activated.
        ME.deciding(DecisionKind::Priority, 3),
        ME.casts(props::COLORLESS_CREATURE.card),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(BAUBLE),
        THEM.tapped(names::ISLAND, 3),
        Resolve,
        // Pass or play the Island drawn for turn.
        THEM.deciding(DecisionKind::Priority, 2),
    ]),
];

const OTAWARA: &str = names::OTAWARA_SOARING_CITY;

pub const CHANNEL_REDUCTION: &[Scenario] =
    &[
        Scenario::new("A legendary creature reduces the generic cost of Channel")
            .interaction(&[names::ADELINE_RESPLENDENT_CATHAR])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ADELINE_RESPLENDENT_CATHAR,
                ],
            )
            .battlefield(P1, &[props::VANILLA.card])
            .hand(P0, &[OTAWARA])
            .actions(&[
                ME.activates(OTAWARA, 1),
                ME.targets(props::VANILLA.card),
                ME.has(Zone::Graveyard, OTAWARA, 1),
                Resolve,
                THEM.has(Zone::Hand, props::VANILLA.card, 1),
            ]),
    ];

/// The first spell costs its printed cost. Two spheres each tax the next spell.
pub const SPELL_TAX: &[Scenario] = &[
    Scenario::new("Two spheres each count the caster's earlier spell")
        .battlefield(P0, &[names::ISLAND; 6])
        .battlefield(P1, &[names::DAMPING_SPHERE; 2])
        .hand(P0, &[props::VANILLA.card; 2])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.tapped(names::ISLAND, 2),
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.tapped(names::ISLAND, 6),
            ME.controls(props::VANILLA.card, 2),
        ]),
    Scenario::new("A sphere counts itself as the third spell")
        .battlefield(P0, &[names::ISLAND; 10])
        .hand(
            P0,
            &[
                props::VANILLA.card,
                props::VANILLA.card,
                names::DAMPING_SPHERE,
                props::EQUIPMENT.card,
            ],
        )
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.casts(names::DAMPING_SPHERE),
            Resolve,
            ME.tapped(names::ISLAND, 6),
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.tapped(names::ISLAND, 10),
        ]),
    Scenario::new("A sphere's tax leaves the spell's mana value unchanged")
        .interaction(&[names::SPELL_SNARE])
        .battlefield(
            P0,
            &[
                names::DAMPING_SPHERE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[names::ISLAND])
        .hand(P0, &[props::EQUIPMENT.card, props::VANILLA.card])
        .hand(P1, &[names::SPELL_SNARE])
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.casts(props::VANILLA.card),
            THEM.casts(names::SPELL_SNARE),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
        ]),
];

/// The spell cap counts noncreature spells without limiting creature spells.
pub const SPELL_CAP: &[Scenario] = &[
    Scenario::new("One noncreature spell does not stop two creature spells")
        .battlefield(
            P0,
            &[
                names::DEAFENING_SILENCE,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(
            P0,
            &[
                props::ARTIFACT.card,
                props::VANILLA.card,
                props::VANILLA.card,
            ],
        )
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 2),
        ]),
    Scenario::new("Casting Deafening Silence uses the noncreature spell for the turn")
        .battlefield(P0, &[names::PLAINS; 2])
        .hand(
            P0,
            &[
                names::DEAFENING_SILENCE,
                props::EQUIPMENT.card,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(names::DEAFENING_SILENCE),
            Resolve,
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Deafening Silence allows an evoked creature after a noncreature spell")
        .interaction(&[names::SOLITUDE])
        .battlefield(P0, &[names::PLAINS])
        .battlefield(P1, &[props::VANILLA.card])
        .hand(
            P0,
            &[names::DEAFENING_SILENCE, names::SOLITUDE, props::FLIER.card],
        )
        .actions(&[
            ME.casts(names::DEAFENING_SILENCE),
            Resolve,
            Action::Cast {
                player: P0,
                card: names::SOLITUDE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Exile, props::FLIER.card, 1),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, names::SOLITUDE),
            ME.target_count(1),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, names::SOLITUDE, 1),
        ]),
    Scenario::new("A countered noncreature spell still counts against the cap")
        .battlefield(
            P0,
            &[names::DEAFENING_SILENCE, names::PLAINS, names::PLAINS],
        )
        .battlefield(P1, &[names::ISLAND; 2])
        .hand(
            P0,
            &[props::EQUIPMENT.card, props::EQUIPMENT.card, names::ISLAND],
        )
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            THEM.casts(names::COUNTERSPELL),
            ME.has(Zone::Graveyard, props::EQUIPMENT.card, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("The controller is limited to one noncreature spell")
        .battlefield(
            P0,
            &[names::DEAFENING_SILENCE, names::PLAINS, names::PLAINS],
        )
        .hand(
            P0,
            &[props::EQUIPMENT.card, props::EQUIPMENT.card, names::ISLAND],
        )
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("The controller's opponent is also limited to one noncreature spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::DEAFENING_SILENCE])
        .battlefield(P1, &[names::PLAINS; 2])
        .hand(
            P1,
            &[props::EQUIPMENT.card, props::EQUIPMENT.card, names::ISLAND],
        )
        .actions(&[
            THEM.casts(props::EQUIPMENT.card),
            Resolve,
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
];

/// "This spell costs {1} less to cast if it targets a creature with flying." is read after its
/// targets are chosen ([CR 601.2f]): "The player determines the total cost of the spell." So two
/// Swamps cast it at the creature with flying alone, and three are all tapped for the one
/// without.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const LESS_BY_ITS_OWN_TARGET: &[Scenario] = &[
    Scenario::new("Swampsnare Trap costs {1} less if it targets a creature with flying")
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[names::SWAMPSNARE_TRAP])
        .battlefield(P1, &[names::AIR_ELEMENTAL, names::CRAW_WURM])
        .actions(&[
            ME.casts(names::SWAMPSNARE_TRAP),
            ME.tapped(names::SWAMP, 2),
            Resolve,
            THEM.has(Zone::Graveyard, names::AIR_ELEMENTAL, 0),
            THEM.pt(names::AIR_ELEMENTAL, -1, 1),
        ]),
    Scenario::new("Swampsnare Trap costs full price for a creature without flying")
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::SWAMPSNARE_TRAP])
        .battlefield(P1, &[names::AIR_ELEMENTAL, names::CRAW_WURM])
        .actions(&[
            ME.casts(names::SWAMPSNARE_TRAP),
            ME.targets(names::CRAW_WURM),
            ME.tapped(names::SWAMP, 3),
            Resolve,
            THEM.pt(names::CRAW_WURM, 1, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::THIRST_FOR_DISCOVERY, SCENARIOS),
    (target_life::TERROR, target_life::LIFE_FOR_TARGETS),
    (less_for_each::ELUGE, less_for_each::FIRST_SPELL),
    (names::THRILL_OF_POSSIBILITY, DISCARD_TO_CAST),
    (names::VILLAGE_RITES, SACRIFICE_TO_CAST),
    (names::TECTONIC_SPLIT, HALF_UP),
    (names::TITHING_BLADE, CRAFT),
    (names::OTAWARA_SOARING_CITY, CHANNEL_REDUCTION),
    (names::QUIRION_RANGER, ONCE_EACH_TURN),
    (names::CHORD_OF_CALLING, CONVOKE),
    (names::IT_THAT_HERALDS_THE_END, X_MANA_VALUE_DISCOUNT),
    (names::VENERATED_LOXODON, CONVOKED),
    (names::KNIGHT_ERRANT_OF_EOS, COUNTED),
    (names::HOGAAK_ARISEN_NECROPOLIS, DELVE_AND_CONVOKE),
    (what_paid::ADIPOSE, what_paid::EMERGED),
    (what_paid::DUST, what_paid::SPARED),
    (what_paid::HATCHLING, what_paid::FROM_TWO_ZONES),
    (names::CRYSTAL_ROD, MAY_PAY),
    (names::DISRUPTOR_FLUTE, NAMED_SPELL_COSTS),
    (names::DAMPING_SPHERE, SPELL_TAX),
    (names::DEAFENING_SILENCE, SPELL_CAP),
    (names::VICIOUS_OFFERING, KICKER_SACRIFICE),
    (names::BLACKBLADE_REFORGED, EQUIP_QUALITY),
    (names::MEMORIAL_VAULT, TOP_X),
    (names::CONSIGN_TO_DUST, STRIVE),
    (names::SAMPLE_COLLECTOR, EVIDENCE),
    (names::SURVEILLANCE_MONITOR, MONITORED),
    (names::EVIDENCE_EXAMINER, EXAMINED),
    (names::AXEBANE_FEROX, WARD),
    (names::BITE_DOWN_ON_CRIME, REDUCED),
    (names::INCINERATOR_OF_THE_GUILTY, INCINERATED),
    (names::LAMPLIGHT_PHOENIX, RISEN),
    (names::CONSPIRACY_UNRAVELER, INSTEAD),
    (names::URGENT_NECROPSY, OF_TARGETS),
    (names::CRYPTEX, FOR_MANA),
    (names::KYLOXS_VOLTSTRIDER, EXILED_WITH),
    (names::TENTH_DISTRICT_HERO, NAMED),
    (names::SWAMPSNARE_TRAP, LESS_BY_ITS_OWN_TARGET),
    (names::AANG_SWIFT_SAVIOR, ACTIVATED),
    (names::KATARA_WATER_TRIBES_HOPE, WATERBEND_X),
    (names::HAMA_THE_BLOODBENDER, WATERBEND_INSTEAD),
    (names::WATERBENDING_LESSON, UNLESS_WATERBEND),
    (unless_tap::BRIDGE, unless_tap::UNLESS_TAP),
    (names::THE_UNAGI_OF_KYOSHI_ISLAND, WARD_WATERBEND),
    (names::BENEVOLENT_RIVER_SPIRIT, FIXED),
    (names::FOGGY_SWAMP_VISIONS, X),
    (names::RUINOUS_WATERBENDING, OPTIONAL),
    (names::SECLUDED_STARFORGE, TAP_X),
    (names::WINTER_CURSED_RIDER, EXILE_X),
    (exact_total::FOUNDRY, EXILE_TOTAL_X),
    (names::BASRI_TOMORROWS_CHAMPION, EXERT_COST),
    (names::HELLISH_SIDESWIPE, SACRIFICED_KIND),
    (names::RADIANT_LOTUS, SACRIFICE_ANY_NUMBER),
    (names::REPURPOSING_BAY, SEARCH_BY_SACRIFICED),
    (names::BOOMMOBILE, MANA_FOR_ABILITIES),
    (names::THE_DOMINION_BRACELET, EXILE_GRANTER),
    (names::ALPHARAEL_STONECHOSEN, RANDOM_DISCARD),
    (names::STEELSWARM_OPERATOR, ABILITY_MANA),
    (names::UNRAVEL, SPENT_ON_COUNTERED),
    (names::ASTELLI_RECLAIMER, SPENT_TARGET),
    (names::SPIRIT_WATER_REVIVAL, REPLACED),
];
