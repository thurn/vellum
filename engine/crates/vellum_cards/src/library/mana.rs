//! Mana ([CR 106](https://yawgatog.com/resources/magic-rules/#R106)).

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

mod granted_life;
mod granted_restricted;
mod monocolored;
mod next_main;
mod outlets;
mod snow;
mod unspent;
mod white_as_red;
pub use outlets::{ONCE_EACH_TURN, OUTLET_MANA};
pub use unspent::{BECOMES_ANOTHER_COLOR, COUNTED, KEPT, LOST_FOR_LIFE, TAKEN};
pub use white_as_red::WHITE_AS_RED;

/// Each hybrid symbol can be paid with either of its colors independently (see CR 107.4e).
const fn citizen(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    const CAST: Scenario = Scenario::new("Gallant Citizen")
        .hand(P0, &[names::GALLANT_CITIZEN])
        .actions(&[
            ME.casts(names::GALLANT_CITIZEN),
            Resolve,
            Resolve,
            ME.controls(names::GALLANT_CITIZEN, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]);
    CAST.titled(name).battlefield(P0, lands)
}

const HYBRID_PAYMENTS: &[Scenario] = &[
    citizen(
        "Gallant Citizen paid for with two green mana",
        &[names::FOREST, names::FOREST],
    ),
    citizen(
        "Gallant Citizen paid for with green and white mana",
        &[names::FOREST, names::PLAINS],
    ),
    citizen(
        "Gallant Citizen paid for with two white mana",
        &[names::PLAINS, names::PLAINS],
    ),
];

/// A choice made on resolution (CR 608.2d) can determine the color of mana the effect adds.
pub const ONE_COLOR_MANA: &[Scenario] =
    &[
        Scenario::new("Deathrite Shaman adds mana of the chosen color on resolution")
            .battlefield(P0, &[names::DEATHRITE_SHAMAN])
            .graveyard(P0, &[names::FOREST])
            .graveyard(P1, &[names::ISLAND])
            .actions(&[
                ME.activates(names::DEATHRITE_SHAMAN, 0),
                ME.targets(names::ISLAND),
                Resolve,
                ME.chooses_color(Colors::RED),
                advance_to(1, TurnStep::PrecombatMain),
                stack(0),
                ME.mana(ManaColor::Red, 1),
                ME.mana(ManaColor::Blue, 0),
            ]),
    ];

/// Mana a triggered ability adds is in its controller's pool like any other
/// ([CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "When an effect instructs
/// a player to add mana, that mana goes into a player's mana pool." Unspent, it is gone once
/// the phase has ended (CR 500.5). The amount is the one settled as the ability was made:
/// three, the mana value of the sorcery countered.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Mana a triggered ability adds is gone once its phase has ended")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(names::ISLAND); 2])
        .hand(P0, &[names::MANA_DRAIN])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .permanents(P1, &[Permanent::new(names::ISLAND); 3])
        .hand(P1, &[props::UNTARGETED_SPELL.card])
        .actions(&[
            THEM.casts(props::UNTARGETED_SPELL.card),
            ME.casts(names::MANA_DRAIN),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.mana(ManaColor::Colorless, 3),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    // The delayed ability leaves the mana pool empty in the opponent's postcombat main phase.
    Scenario::new("Mana Drain: the countered spell's mana value at the caster's next main phase")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[names::MANA_DRAIN])
        .library(P0, &[names::PLAINS])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[names::TIMETWISTER])
        .actions(&[
            THEM.casts(names::TIMETWISTER),
            ME.casts(names::MANA_DRAIN),
            THEM.has(Zone::Graveyard, names::TIMETWISTER, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Colorless, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.mana(ManaColor::Colorless, 3),
        ]),
];

pub const EQUIVALENT_SOURCES: &[Scenario] =
    &[
        Scenario::new("Equivalent lands pay without a payment choice")
            .hand(P0, &[props::VANILLA.card])
            .battlefield(P0, &[names::ISLAND; 3])
            .actions(&[
                ME.casts(props::VANILLA.card),
                stack(1),
                ME.tapped(names::ISLAND, 2),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
            ]),
    ];

pub const FLOATING_MANA: &[Scenario] =
    &[
        Scenario::new("A payment that floats mana is a distinct choice")
            .hand(P0, &[props::VANILLA.card])
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::MANA_CRYPT])
            .actions(&[
                ME.casts(props::VANILLA.card),
                ME.deciding(DecisionKind::PaymentPlan, 2),
                // One Island pays {U}, and Mana Crypt pays {1} with {C} left over.
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 }),
                stack(1),
                ME.tapped(names::MANA_CRYPT, 1),
                ME.tapped(names::ISLAND, 1),
                ME.mana(ManaColor::Colorless, 1),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
            ]),
    ];

/// Priced mana abilities (CR 605.3a): activating a mana ability whose cost includes mana
/// requires paying that mana from another source or the pool first, and sequences of priced
/// sources must spend the right colors to leave the target cost payable.
pub const PRICED_MANA: &[Scenario] = &[
    Scenario::new("A priced mana source alone cannot pay for a one-mana spell")
        .battlefield(P0, &[names::AZORIUS_SIGNET])
        .hand(P0, &[props::EQUIPMENT.card, names::ISLAND])
        .actions(&[
            // Only Pass and playing the Island are legal: the Signet cannot pay its own {1}.
            ME.deciding(DecisionKind::Priority, 2),
            ME.has(Zone::Hand, props::EQUIPMENT.card, 1),
            ME.controls(props::EQUIPMENT.card, 0),
        ]),
    Scenario::new("A Signet and an Island pay {W}{U}")
        .battlefield(P0, &[names::AZORIUS_SIGNET, names::ISLAND])
        .hand(P0, &[props::ARTIFACT.card, props::EQUIPMENT.card])
        .actions(&[
            // {W} from the Signet casts Portable Hole and leaves {U} floating, which pays {1}.
            ME.casts(props::ARTIFACT.card),
            ME.mana(ManaColor::Blue, 1),
            Resolve,
            ME.controls(props::ARTIFACT.card, 1),
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 1),
            ME.tapped(names::AZORIUS_SIGNET, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Simian Spirit Guide pays for Azorius Signet's mana ability")
        .interaction(&[names::SIMIAN_SPIRIT_GUIDE])
        .battlefield(P0, &[names::AZORIUS_SIGNET])
        .hand(P0, &[names::SIMIAN_SPIRIT_GUIDE, props::VANILLA.card])
        .actions(&[
            ME.casts(props::VANILLA.card),
            ME.has(Zone::Exile, names::SIMIAN_SPIRIT_GUIDE, 1),
            ME.tapped(names::AZORIUS_SIGNET, 1),
            ME.mana(ManaColor::Red, 0),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
        ]),
    Scenario::new("Two Signets and one land pay {1}{W}{W} only by spending {U} into the second")
        .battlefield(
            P0,
            &[names::AZORIUS_SIGNET, names::AZORIUS_SIGNET, names::ISLAND],
        )
        .hand(P0, &[props::FLIER.card])
        .actions(&[
            ME.casts(props::FLIER.card),
            Resolve,
            ME.controls(props::FLIER.card, 1),
            ME.tapped(names::AZORIUS_SIGNET, 2),
            ME.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("Mana left floating by a priced payment stays in the pool")
        .battlefield(P0, &[names::AZORIUS_SIGNET, names::ISLAND])
        .hand(P0, &[props::ARTIFACT.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            ME.mana(ManaColor::Blue, 1),
            ME.tapped(names::AZORIUS_SIGNET, 1),
            ME.tapped(names::ISLAND, 1),
            Resolve,
            ME.controls(props::ARTIFACT.card, 1),
        ]),
];

/// Triggered mana abilities from a resolving spell (CR 605.1b, CR 106.12): High Tide adds
/// an additional {U} whenever any player taps an Island for mana until end of turn.
pub const HIGH_TIDE: &[Scenario] = &[
    Scenario::new("High Tide makes an Island produce {U}{U}")
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[names::HIGH_TIDE, props::VANILLA.card])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.tapped(names::ISLAND, 2),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Two High Tides make an Island produce three {U}")
        .battlefield(P0, &[names::ISLAND; 3])
        .hand(
            P0,
            &[
                names::HIGH_TIDE,
                names::HIGH_TIDE,
                props::VANILLA.card,
                props::EQUIPMENT.card,
            ],
        )
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(names::HIGH_TIDE),
            Resolve,
            // Empty the floating {U} from the second High Tide before testing one Island.
            advance_to(1, TurnStep::PostcombatMain),
            ME.mana(ManaColor::Blue, 0),
            ME.casts(props::VANILLA.card),
            ME.mana(ManaColor::Blue, 1),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.casts(props::EQUIPMENT.card),
            ME.mana(ManaColor::Blue, 0),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 1),
            ME.tapped(names::ISLAND, 3),
        ]),
    Scenario::new("Tundra tapped for {W} under High Tide adds an additional {U}")
        .battlefield(P0, &[names::ISLAND, props::NONBASIC_LAND.card])
        .hand(P0, &[names::HIGH_TIDE, props::ARTIFACT.card])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(props::ARTIFACT.card),
            ME.mana(ManaColor::Blue, 1),
            ME.tapped(props::NONBASIC_LAND.card, 1),
            Resolve,
            ME.controls(props::ARTIFACT.card, 1),
        ]),
    Scenario::new("High Tide adds {U} when the opponent taps an Island for mana")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND])
        .hand(P0, &[names::HIGH_TIDE])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[props::VANILLA.card])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            THEM.casts(props::VANILLA.card),
            THEM.controls(props::VANILLA.card, 1),
            THEM.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("High Tide ends at cleanup")
        .battlefield(P0, &[names::ISLAND])
        .hand(P0, &[names::HIGH_TIDE, props::VANILLA.card])
        .library(P0, &[props::EQUIPMENT.card; 2])
        .library(P1, &[props::EQUIPMENT.card; 2])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            // Only Pass and casting the drawn Equipment are legal; Vanilla ({1}{U}) cannot be paid.
            ME.deciding(DecisionKind::Priority, 2),
            ME.controls(props::VANILLA.card, 0),
        ]),
    Scenario::new("A spell paid with one Island under High Tide leaves {U} floating")
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[names::HIGH_TIDE, props::EQUIPMENT.card])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            ME.mana(ManaColor::Blue, 1),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 1),
        ]),
    Scenario::new("Under High Tide, paying {2}{B} taps one Island instead of two Plains")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::HIGH_TIDE, props::FLASH_CREATURE.card])
        .actions(&[
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(props::FLASH_CREATURE.card),
            ME.tapped(names::ISLAND, 2),
            ME.tapped(names::SWAMP, 1),
            ME.tapped(names::PLAINS, 0),
            Resolve,
            ME.controls(props::FLASH_CREATURE.card, 1),
        ]),
];

/// Permanent triggered mana abilities (CR 605.1b, CR 106.12): Mana Flare adds one mana of any
/// type a land produced whenever any player taps a land for mana.
pub const MANA_FLARE: &[Scenario] = &[
    Scenario::new("Mana Flare makes an Island produce {U}{U} for its controller")
        .battlefield(P0, &[names::MANA_FLARE, names::ISLAND])
        .hand(P0, &[props::VANILLA.card])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Mana Flare makes an Island produce {U}{U} for the opponent")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::MANA_FLARE])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[props::VANILLA.card])
        .actions(&[
            THEM.casts(props::VANILLA.card),
            THEM.controls(props::VANILLA.card, 1),
            THEM.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("Under Mana Flare, a land tapped for two types adds one of the chosen type")
        .interaction(&[names::SKYCLOUD_EXPANSE])
        .battlefield(
            P0,
            &[names::MANA_FLARE, names::SKYCLOUD_EXPANSE, names::ISLAND],
        )
        .hand(P0, &[props::FLIER.card])
        .actions(&[
            // Island makes {U}{U} under Mana Flare; {U} activates Skycloud Expanse for {W}{U}
            // plus Mana Flare's chosen {W}, paying {1}{W}{W} and leaving {U} floating.
            ME.casts(props::FLIER.card),
            Resolve,
            ME.controls(props::FLIER.card, 1),
            ME.tapped(names::SKYCLOUD_EXPANSE, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::White, 0),
            ME.mana(ManaColor::Blue, 1),
        ]),
];

/// Aura triggered mana abilities (CR 605.1b, CR 106.12): Wild Growth adds an additional {G}
/// to the enchanted land's controller whenever that land is tapped for mana.
pub const WILD_GROWTH: &[Scenario] = &[
    Scenario::new("Wild Growth's enchanted land makes its own mana and {G}")
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .hand(P0, &[names::WILD_GROWTH, props::VANILLA.card])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::ISLAND),
            Resolve,
            // Forest is tapped for Wild Growth; the enchanted Island alone pays {1}{U}.
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Green, 0),
        ]),
    Scenario::new("Wild Growth on an opponent's land gives the {G} to that land's controller")
        .battlefield(P0, &[names::FOREST])
        .hand(P0, &[names::WILD_GROWTH])
        .library(P0, &[names::PLAINS; 2])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[props::VANILLA.card])
        .library(P1, &[names::PLAINS; 2])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::ISLAND),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(props::VANILLA.card),
            THEM.controls(props::VANILLA.card, 1),
            THEM.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("A lone Reflecting Pool enchanted by Wild Growth cannot pay {G}")
        .interaction(&[names::REFLECTING_POOL])
        .battlefield(P0, &[names::FOREST])
        .hand(P0, &[names::WILD_GROWTH])
        .battlefield(P1, &[names::REFLECTING_POOL])
        .hand(P1, &[names::WILD_GROWTH])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::REFLECTING_POOL),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            // The Pool's controller can pass or play the Island they drew.
            THEM.deciding(DecisionKind::Priority, 2),
            THEM.has(Zone::Hand, names::WILD_GROWTH, 1),
            THEM.tapped(names::REFLECTING_POOL, 0),
            THEM.mana(ManaColor::Green, 0),
        ]),
];

/// Mana-multiplying replacement effects (CR 106.12b): Mana Reflection multiplies the tapped
/// ability's own product without multiplying triggered mana abilities (`ManaChange::Adds`),
/// and multiple copies multiply together.
pub const MANA_REFLECTION: &[Scenario] = &[
    Scenario::new("Mana Reflection doubles an Island")
        .battlefield(P0, &[names::MANA_REFLECTION, names::ISLAND])
        .hand(P0, &[props::VANILLA.card])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Mana Reflection doubles a Mana Crypt")
        .interaction(&[names::MANA_CRYPT])
        .battlefield(P0, &[names::MANA_REFLECTION, names::MANA_CRYPT])
        .hand(P0, &[props::EQUIPMENT.card; 4])
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 4),
            ME.tapped(names::MANA_CRYPT, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Two Mana Reflections quadruple an Island")
        .battlefield(
            P0,
            &[
                names::MANA_REFLECTION,
                names::MANA_REFLECTION,
                names::ISLAND,
            ],
        )
        .hand(P0, &[props::PLANESWALKER.card])
        .actions(&[
            ME.casts(props::PLANESWALKER.card),
            Resolve,
            ME.controls(props::PLANESWALKER.card, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
        ]),
    Scenario::new("Mana Reflection with High Tide makes three blue from an Island, not four")
        .interaction(&[names::HIGH_TIDE])
        .battlefield(P0, &[names::MANA_REFLECTION, names::ISLAND, names::ISLAND])
        .hand(
            P0,
            &[names::HIGH_TIDE, props::EQUIPMENT.card, props::VANILLA.card],
        )
        .actions(&[
            // First Island makes {U}{U}: {U} casts High Tide and {U} casts the Equipment.
            ME.casts(names::HIGH_TIDE),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            // Second Island makes {U}{U} (doubled) + {U} (High Tide) = {U}{U}{U}, leaving 1 blue
            // after {1}{U} (not 2, as four blue would).
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.mana(ManaColor::Blue, 1),
        ]),
];

/// Reading what a source could produce (CR 106.7): Reflecting Pool makes any type a land its
/// controller controls could produce, ignoring costs and tapped state, with a least fixed point
/// so two Reflecting Pools alone make nothing and may still be tapped.
pub const REFLECTING_POOL: &[Scenario] = &[
    Scenario::new("Reflecting Pool with a Tundra makes white or blue")
        .permanents(
            P0,
            &[
                Permanent::new(names::TUNDRA).tapped(),
                Permanent::new(names::REFLECTING_POOL),
                Permanent::new(names::REFLECTING_POOL),
                Permanent::new(names::REFLECTING_POOL),
            ],
        )
        .hand(P0, &[props::ARTIFACT.card, props::VANILLA.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            Resolve,
            ME.casts(props::VANILLA.card),
            Resolve,
            ME.controls(props::ARTIFACT.card, 1),
            ME.controls(props::VANILLA.card, 1),
            ME.tapped(names::REFLECTING_POOL, 3),
        ]),
    Scenario::new("Reflecting Pool can float blue beside an Island and a Plains")
        .battlefield(P0, &[names::REFLECTING_POOL, names::ISLAND, names::PLAINS])
        .actions(&[
            ME.activates(names::REFLECTING_POOL, 0),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Blue, 1),
            ME.mana(ManaColor::White, 0),
        ]),
    Scenario::new("Two Reflecting Pools alone make nothing and may still be tapped")
        .battlefield(P0, &[names::REFLECTING_POOL, names::REFLECTING_POOL])
        .actions(&[
            ME.activates(names::REFLECTING_POOL, 0),
            ME.tapped(names::REFLECTING_POOL, 1),
            ME.mana(ManaColor::White, 0),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Reflecting Pool reads a land's ability whose cost cannot be paid")
        .interaction(&[names::SKYCLOUD_EXPANSE])
        .battlefield(P0, &[names::REFLECTING_POOL, names::SKYCLOUD_EXPANSE])
        .hand(P0, &[props::ARTIFACT.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            Resolve,
            ME.controls(props::ARTIFACT.card, 1),
            ME.tapped(names::REFLECTING_POOL, 1),
            ME.tapped(names::SKYCLOUD_EXPANSE, 0),
        ]),
];

/// Granted mana abilities (CR 613.1f, CR 302.6, CR 113.2c): Gemhide Sliver grants all Slivers
/// "{T}: Add one mana of any color."
pub const GRANTED_MANA: &[Scenario] = &[
    Scenario::new("A Sliver that entered this turn cannot tap for granted mana")
        .battlefield(P0, &[names::FOREST, names::ISLAND])
        .hand(P0, &[names::GEMHIDE_SLIVER, props::EQUIPMENT.card])
        .actions(&[
            ME.casts(names::GEMHIDE_SLIVER),
            Resolve,
            ME.controls(names::GEMHIDE_SLIVER, 1),
            // Both lands are tapped and Gemhide Sliver entered this turn (CR 302.6), so only Pass
            // is legal.
            ME.deciding(DecisionKind::Priority, 1),
        ]),
    Scenario::new("An opponent's Sliver has the granted mana ability and its controller uses it")
        .interaction(&[names::METALLIC_SLIVER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::GEMHIDE_SLIVER])
        .battlefield(P1, &[names::METALLIC_SLIVER])
        .hand(P1, &[props::EQUIPMENT.card])
        .actions(&[
            THEM.casts(props::EQUIPMENT.card),
            THEM.tapped(names::METALLIC_SLIVER, 1),
            THEM.controls(props::EQUIPMENT.card, 1),
        ]),
    Scenario::new("Two Gemhide Slivers offer one mana option for a Sliver")
        .battlefield(P0, &[names::GEMHIDE_SLIVER, names::GEMHIDE_SLIVER])
        .hand(P0, &[props::EQUIPMENT.card])
        .actions(&[
            // Both Gemhide Slivers grant the same ability; casting {1} taps one without a payment
            // choice between duplicate granted instances.
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.tapped(names::GEMHIDE_SLIVER, 1),
            ME.controls(props::EQUIPMENT.card, 1),
        ]),
    Scenario::new("Granted mana from Gemhide Sliver pays for a spell")
        .battlefield(P0, &[names::GEMHIDE_SLIVER, names::FOREST])
        .hand(P0, &[props::GREEN_WHITE_CREATURE.card])
        .actions(&[
            // Forest pays {G} and Gemhide Sliver taps for {W} to cast a {G}{W} creature.
            ME.casts(props::GREEN_WHITE_CREATURE.card),
            Resolve,
            ME.tapped(names::GEMHIDE_SLIVER, 1),
            ME.tapped(names::FOREST, 1),
            ME.controls(props::GREEN_WHITE_CREATURE.card, 1),
        ]),
];

/// Two mana from a land become one, and an Aura can still add mana to the result.
pub const LAND_MANA_REPLACEMENT: &[Scenario] = &[
    Scenario::new("Wild Growth adds green after the land makes one colorless")
        .interaction(&[names::ANCIENT_TOMB, names::WILD_GROWTH])
        .battlefield(P0, &[names::FOREST, names::ANCIENT_TOMB])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .hand(P0, &[names::WILD_GROWTH, props::GREEN_CREATURE.card])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::ANCIENT_TOMB),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(props::GREEN_CREATURE.card),
            Resolve,
            ME.controls(props::GREEN_CREATURE.card, 1),
            ME.tapped(names::ANCIENT_TOMB, 1),
            ME.tapped(names::FOREST, 0),
            ME.mana(ManaColor::Colorless, 0),
            ME.life(18),
        ]),
    Scenario::new("Doubling one mana makes the threshold replacement apply")
        .interaction(&[names::MANA_REFLECTION])
        .battlefield(P0, &[names::ISLAND, names::MANA_REFLECTION])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .hand(P0, &[props::EQUIPMENT.card])
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 1),
            ME.tapped(names::ISLAND, 1),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Doubling Ancient Tomb's two mana before replacing it leaves one")
        .interaction(&[names::ANCIENT_TOMB, names::MANA_REFLECTION])
        .battlefield(P0, &[names::ANCIENT_TOMB, names::MANA_REFLECTION])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .actions(&[
            ME.activates(names::ANCIENT_TOMB, 0),
            ME.picks(names::MANA_REFLECTION),
            ME.mana(ManaColor::Colorless, 1),
            ME.life(18),
        ]),
    Scenario::new("Replacing Ancient Tomb's two mana before doubling it leaves two")
        .interaction(&[names::ANCIENT_TOMB, names::MANA_REFLECTION])
        .battlefield(P0, &[names::ANCIENT_TOMB, names::MANA_REFLECTION])
        .battlefield(P1, &[names::DAMPING_SPHERE])
        .actions(&[
            ME.activates(names::ANCIENT_TOMB, 0),
            ME.picks(names::DAMPING_SPHERE),
            ME.mana(ManaColor::Colorless, 2),
            ME.life(18),
        ]),
];

/// "Add two mana in any combination of colors. Spend this mana only to cast Lesson spells.": each
/// of the two has its own color and the same restriction ([CR 106.6]).
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
pub const TWO_RESTRICTED_COLORS: &[Scenario] = &[
    Scenario::new("Hermitic Herbalist's {U} and {G} pay for a Lesson")
        .interaction(&[names::SHARED_ROOTS])
        .battlefield(P0, &[names::HERMITIC_HERBALIST])
        .hand(P0, &[names::SHARED_ROOTS, props::GREEN_CREATURE.card])
        .library(P0, &[names::FOREST; 2])
        .actions(&[
            ME.activates(names::HERMITIC_HERBALIST, 1),
            ME.chooses_color(Colors::BLUE),
            ME.chooses_color(Colors::GREEN),
            // Passing or the Lesson: the mana can't pay for Grizzly Bears.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(names::SHARED_ROOTS),
            Resolve,
            ME.picks_up_to(names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new("Hermitic Herbalist's two mana pays a Lesson's whole cost in one payment")
        .interaction(&[names::SHARED_ROOTS])
        .battlefield(P0, &[names::HERMITIC_HERBALIST])
        .hand(P0, &[names::SHARED_ROOTS])
        .library(P0, &[names::FOREST; 2])
        .actions(&[
            ME.casts(names::SHARED_ROOTS),
            ME.tapped(names::HERMITIC_HERBALIST, 1),
            Resolve,
            ME.picks_up_to(names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new("Hermitic Herbalist's two mana pays for no other spell and no ability")
        .battlefield(P0, &[names::HERMITIC_HERBALIST, props::EQUIPMENT.card])
        .hand(P0, &[props::GREEN_CREATURE.card, props::EQUIPMENT.card])
        .actions(&[
            ME.activates(names::HERMITIC_HERBALIST, 1),
            ME.chooses_color(Colors::BLUE),
            ME.chooses_color(Colors::GREEN),
            // Only passing: neither {1}{G}, {1} nor an equip cost of {1} is payable.
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
const DUAL_AND_ANY_COLOR: &[Scenario] =
    &[
        Scenario::new("Rune-Sealed Wall uses a two-color land and a land that can make any color")
            .interaction(&[
                names::ACCESS_TUNNEL,
                names::FESTERING_GULCH,
                names::GATEWAY_PLAZA,
            ])
            .battlefield(
                P0,
                &[
                    names::ACCESS_TUNNEL,
                    names::FESTERING_GULCH,
                    names::GATEWAY_PLAZA,
                ],
            )
            .hand(P0, &[names::RUNE_SEALED_WALL])
            .actions(&[
                ME.casts(names::RUNE_SEALED_WALL),
                Resolve,
                ME.controls(names::RUNE_SEALED_WALL, 1),
            ]),
    ];

/// "Spend this mana only to cast an Ally spell or activate an ability of an Ally source." pays
/// for the ability of an Ally card in a graveyard, since a source is an object in any zone
/// ([CR 113.7]): "The source of an ability is the object that generated it." It pays for no
/// ability of a creature that is no Ally ([CR 106.6]): "Some spells or abilities that produce
/// mana restrict how that mana can be spent".
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
/// [CR 113.7]: https://yawgatog.com/resources/magic-rules/#R1137
pub const ABILITIES_OF_SOURCES: &[Scenario] = &[
    Scenario::new("Mana for Ally sources pays for an Ally card's ability in a graveyard")
        .interaction(&[names::MERCHANT_OF_MANY_HATS])
        .battlefield(
            P0,
            &[
                names::JASMINE_DRAGON_TEA_SHOP,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[names::MERCHANT_OF_MANY_HATS])
        .actions(&[
            ME.activates(names::MERCHANT_OF_MANY_HATS, 0),
            ME.tapped(names::JASMINE_DRAGON_TEA_SHOP, 1),
            Resolve,
            ME.has(Zone::Hand, names::MERCHANT_OF_MANY_HATS, 1),
        ]),
    Scenario::new("Mana for Ally sources doesn't pay for another creature's ability")
        .interaction(&[names::KOR_SKY_CLIMBER, names::FIRE_SAGES])
        .battlefield(
            P0,
            &[
                names::JASMINE_DRAGON_TEA_SHOP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FIRE_SAGES,
                names::KOR_SKY_CLIMBER,
            ],
        )
        .actions(&[
            ME.can_activate(names::FIRE_SAGES, true),
            ME.activates(names::KOR_SKY_CLIMBER, 0),
            Resolve,
            ME.can_activate(names::FIRE_SAGES, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::GALLANT_CITIZEN, HYBRID_PAYMENTS),
    (names::TEMUR_TAWNYBACK, monocolored::PAYMENTS),
    (names::BERG_STRIDER, snow::SPENT),
    (names::FROSTPEAK_YETI, snow::ACTIVATED),
    (names::ICEHIDE_GOLEM, snow::CAST),
    (names::TEMUR_TAWNYBACK, monocolored::CHANGED),
    (names::TEMUR_TAWNYBACK, monocolored::READ),
    (names::RUNE_SEALED_WALL, DUAL_AND_ANY_COLOR),
    (names::MANA_DRAIN, SCENARIOS),
    (names::MANA_SCULPT, next_main::SPENT_ON_THE_TARGET),
    (names::DEATHRITE_SHAMAN, ONE_COLOR_MANA),
    (names::MANA_CRYPT, FLOATING_MANA),
    (props::VANILLA.card, EQUIVALENT_SOURCES),
    (names::AZORIUS_SIGNET, PRICED_MANA),
    (names::KRARK_CLAN_IRONWORKS, OUTLET_MANA),
    (names::BARRELS_OF_BLASTING_JELLY, ONCE_EACH_TURN),
    (names::HERMITIC_HERBALIST, TWO_RESTRICTED_COLORS),
    (names::OZAI_THE_PHOENIX_KING, BECOMES_ANOTHER_COLOR),
    (names::OZAI_THE_PHOENIX_KING, COUNTED),
    (names::THE_LAST_AGNI_KAI, KEPT),
    (names::YURLOK_OF_SCORCH_THRASH, LOST_FOR_LIFE),
    (names::DRAIN_POWER, TAKEN),
    (names::SUNGLASSES_OF_URZA, WHITE_AS_RED),
    (names::JASMINE_DRAGON_TEA_SHOP, ABILITIES_OF_SOURCES),
    (names::HIGH_TIDE, HIGH_TIDE),
    (names::MANA_FLARE, MANA_FLARE),
    (names::WILD_GROWTH, WILD_GROWTH),
    (names::DAMPING_SPHERE, LAND_MANA_REPLACEMENT),
    (names::MANA_REFLECTION, MANA_REFLECTION),
    (names::REFLECTING_POOL, REFLECTING_POOL),
    (names::GEMHIDE_SLIVER, GRANTED_MANA),
    (granted_life::MONUMENT, granted_life::FROM_CAVES),
    (
        granted_restricted::MMMENON,
        granted_restricted::FROM_OUTSIDE_THE_HAND,
    ),
];
