// Generated from the card store by `just card header`: notes go below the end marker.
//! Kathril, Aspect Warper {2}{W}{B}{G}
//! Legendary Creature — Nightmare Insect, 3/3
//!
//! When Kathril enters, put a flying counter on any creature you control if a creature card in your
//! graveyard has flying. Repeat this process for first strike, double strike, deathtouch, hexproof,
//! indestructible, lifelink, menace, reach, trample, and vigilance. Then put a +1/+1 counter on
//! Kathril for each counter put on a creature this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_CREATURES: Objects = permanents(creature_you_control());

/// "Hexproof from [quality]", any of them.
const FROM_A_QUALITY: &[Filter] = &[
    Filter::Keywords(Keywords::HEXPROOF_FROM_WHITE),
    Filter::Keywords(Keywords::HEXPROOF_FROM_BLUE),
    Filter::Keywords(Keywords::HEXPROOF_FROM_BLACK),
    Filter::Keywords(Keywords::HEXPROOF_FROM_RED),
    Filter::Keywords(Keywords::HEXPROOF_FROM_GREEN),
    Filter::Keywords(Keywords::HEXPROOF_FROM_MONOCOLORED),
    Filter::Keywords(Keywords::HEXPROOF_FROM_MULTICOLORED),
    Filter::Keywords(Keywords::HEXPROOF_FROM_INSTANTS),
    Filter::Keywords(Keywords::HEXPROOF_FROM_PLANESWALKERS),
    Filter::Keywords(Keywords::HEXPROOF_FROM_ABILITIES),
];

/// One pass of the process: if a creature card in your graveyard passes `$had`, you choose a
/// creature you control and put a `$kind` counter on it.
macro_rules! step {
    ($kind:ident, $($had:expr),+) => {
        if_then(
            exists(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[Filter::Types(Types::CREATURE), $($had),+]),
            )),
            &sequence(&[
                choose(
                    you(),
                    YOUR_CREATURES,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::$kind,
                    count: Amount::Fixed(1),
                },
            ]),
        )
    };
}

// Each ability is its own pass in the printed order, and each "hexproof from" is a hexproof
// ability of its own (see CR 702.11d), as the card's ruling on variants says.
static WARP: Effect = sequence(&[
    step!(Flying, Filter::Keywords(Keywords::FLYING)),
    step!(FirstStrike, Filter::Keywords(Keywords::FIRST_STRIKE)),
    step!(DoubleStrike, Filter::Keywords(Keywords::DOUBLE_STRIKE)),
    step!(Deathtouch, Filter::Keywords(Keywords::DEATHTOUCH)),
    // A search for hexproof also finds a "hexproof from", so plain hexproof excludes those.
    step!(
        Hexproof,
        Filter::Keywords(Keywords::HEXPROOF),
        Filter::Not(&Filter::AnyOf(FROM_A_QUALITY))
    ),
    step!(
        HexproofFromWhite,
        Filter::Keywords(Keywords::HEXPROOF_FROM_WHITE)
    ),
    step!(
        HexproofFromBlue,
        Filter::Keywords(Keywords::HEXPROOF_FROM_BLUE)
    ),
    step!(
        HexproofFromBlack,
        Filter::Keywords(Keywords::HEXPROOF_FROM_BLACK)
    ),
    step!(
        HexproofFromRed,
        Filter::Keywords(Keywords::HEXPROOF_FROM_RED)
    ),
    step!(
        HexproofFromGreen,
        Filter::Keywords(Keywords::HEXPROOF_FROM_GREEN)
    ),
    step!(
        HexproofFromMonocolored,
        Filter::Keywords(Keywords::HEXPROOF_FROM_MONOCOLORED)
    ),
    step!(
        HexproofFromMulticolored,
        Filter::Keywords(Keywords::HEXPROOF_FROM_MULTICOLORED)
    ),
    step!(
        HexproofFromInstants,
        Filter::Keywords(Keywords::HEXPROOF_FROM_INSTANTS)
    ),
    step!(
        HexproofFromPlaneswalkers,
        Filter::Keywords(Keywords::HEXPROOF_FROM_PLANESWALKERS)
    ),
    step!(
        HexproofFromActivatedAndTriggeredAbilities,
        Filter::Keywords(Keywords::HEXPROOF_FROM_ABILITIES)
    ),
    step!(Indestructible, Filter::Keywords(Keywords::INDESTRUCTIBLE)),
    step!(Lifelink, Filter::Keywords(Keywords::LIFELINK)),
    step!(Menace, Filter::Keywords(Keywords::MENACE)),
    step!(Reach, Filter::Keywords(Keywords::REACH)),
    step!(Trample, Filter::Keywords(Keywords::TRAMPLE)),
    step!(Vigilance, Filter::Keywords(Keywords::VIGILANCE)),
    Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::CountersPutThisWay,
    },
]);

pub static CARD: CardDef = Printed::KathrilAspectWarper
    .abilities(&[when_enters(&WARP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATHRIL: &str = Card::KathrilAspectWarper;
    // First strike and hexproof from black.
    const KNIGHT: &str = Card::KnightOfGrace;
    // Hexproof from white.
    const MALICE: &str = Card::KnightOfMalice;
    // Reach and hexproof from blue.
    const WEAVER: &str = Card::SporewebWeaver;
    // Plain hexproof.
    const SCOUT: &str = "Gladecover Scout";
    const HAWK: &str = "Suntail Hawk";
    const BEARS: &str = "Grizzly Bears";
    const SOLEMNITY: &str = Card::Solemnity;
    const SEASON: &str = Card::DoublingSeason;
    const BOLT: &str = Card::LightningBolt;

    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Swamp,
        Card::Forest,
        Card::Plains,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each hexproof variant is a counter of its own and no plain hexproof")
            .interaction(&[KNIGHT, MALICE, WEAVER])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[KNIGHT, MALICE, WEAVER])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.counters(KATHRIL, CounterKind::FirstStrike, 1),
                ME.counters(KATHRIL, CounterKind::HexproofFromBlack, 1),
                ME.counters(KATHRIL, CounterKind::HexproofFromWhite, 1),
                ME.counters(KATHRIL, CounterKind::HexproofFromBlue, 1),
                ME.counters(KATHRIL, CounterKind::Hexproof, 0),
                ME.counters(KATHRIL, CounterKind::Reach, 1),
                ME.counters(KATHRIL, CounterKind::PlusOne, 5),
            ]),
        Scenario::new("plain hexproof and a hexproof from are two counters")
            .interaction(&[SCOUT, MALICE])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[SCOUT, MALICE])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.counters(KATHRIL, CounterKind::Hexproof, 1),
                ME.counters(KATHRIL, CounterKind::HexproofFromWhite, 1),
                ME.counters(KATHRIL, CounterKind::FirstStrike, 1),
                ME.counters(KATHRIL, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("each ability goes on the creature you choose for it")
            .interaction(&[KNIGHT, HAWK])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[KNIGHT, HAWK])
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.picks(BEARS),
                ME.picks(KATHRIL),
                ME.picks(BEARS),
                ME.counters(BEARS, CounterKind::Flying, 1),
                ME.counters(KATHRIL, CounterKind::FirstStrike, 1),
                ME.counters(BEARS, CounterKind::HexproofFromBlack, 1),
                ME.counters(KATHRIL, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("a counter that cannot be put is not counted")
            .interaction(&[HAWK, SOLEMNITY])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[HAWK])
            .battlefield(
                P0,
                &[
                    SOLEMNITY,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.counters(KATHRIL, CounterKind::Flying, 0),
                ME.counters(KATHRIL, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("counters are counted, not abilities")
            .interaction(&[HAWK, SEASON])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[HAWK])
            .battlefield(
                P0,
                &[
                    SEASON,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.counters(KATHRIL, CounterKind::Flying, 2),
                // Two counters were put, and Doubling Season doubles those two.
                ME.counters(KATHRIL, CounterKind::PlusOne, 4),
            ]),
        Scenario::new("with no creature left to choose nothing is put")
            .interaction(&[HAWK, BOLT])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[HAWK])
            .battlefield(P0, LANDS)
            .hand(P1, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(KATHRIL),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, KATHRIL, 1),
            ]),
        Scenario::new("only your own graveyard is read")
            .interaction(&[HAWK, KNIGHT])
            .hand(P0, &[KATHRIL])
            .graveyard(P0, &[HAWK])
            .graveyard(P1, &[KNIGHT])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(KATHRIL),
                Resolve,
                Resolve,
                ME.counters(KATHRIL, CounterKind::Flying, 1),
                ME.counters(KATHRIL, CounterKind::FirstStrike, 0),
                ME.counters(KATHRIL, CounterKind::PlusOne, 1),
            ]),
    ];
}
