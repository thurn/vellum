//! Costs that untap permanents, and effects that read what a cost or an activation was paid with
//! ([CR 601.2h]): "The player pays the total cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_card::{Castings, CounterKind, FaceIx, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props};

const FOUNTAIN: &str = names::HALO_FOUNTAIN;
const FIXER: &str = names::JETMIRS_FIXER;
const PARAGON: &str = names::PARAGON_OF_MODERNITY;
const RHOX: &str = names::SECURITY_RHOX;
const EXPLOSION: &str = names::CORPSE_EXPLOSION;
const STOCKPILE: &str = names::NECROMANCERS_STOCKPILE;
const CORPSE: &str = names::WALKING_CORPSE;
const CHANGELING: &str = names::CHANGELING_OUTCAST;
const RIP: &str = names::REST_IN_PEACE;
const CREMATE: &str = names::CREMATE;
const STIFLE: &str = names::STIFLE;
const STEAL: &str = names::STEAL_ENCHANTMENT;
const ZOMBIE: &str = "Zombie Token";
const PILGRIM: &str = names::AVACYNS_PILGRIM;
const JEWEL: &str = names::THE_ENIGMA_JEWEL;
const GOYF: &str = names::TARMOGOYF;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = props::GREEN_CREATURE.card;
const TREASURE: &str = "Treasure Token";
/// The card that makes the Treasures a scenario starts with.
const MAKER: &str = names::STRIKE_IT_RICH;
const CITIZEN: &str = "Citizen Token";
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

const ISARETH: &str = names::ISARETH_THE_AWAKENER;
const INVOCATION: &str = names::VIVIENS_INVOCATION;
const THOPTER: &str = names::ORNITHOPTER;
const CAGE: &str = names::GRAFDIGGERS_CAGE;
const BOLT: &str = names::LIGHTNING_BOLT;
const OOZE: &str = names::SCAVENGING_OOZE;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const ILLUSION: &str = names::PHANTASMAL_BEAR;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
const LIONS: &str = names::SAVANNAH_LIONS;

const TAPPED_BEARS: Permanent = Permanent::new(BEARS).tapped();
const LAND: Permanent = Permanent::new(PLAINS);

/// "Untap two tapped creatures you control" ([CR 701.26b]): "Only tapped permanents can be
/// untapped." A creature tapped for the ability's mana is one, since mana abilities are activated
/// before costs are paid (see CR 601.2g).
///
/// [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b
const UNTAPS: &[Scenario] = &[
    Scenario::new("Avacyn's Pilgrim is tapped for Halo Fountain's mana and untapped for its cost")
        .interaction(&[PILGRIM])
        .battlefield(P0, &[FOUNTAIN, PILGRIM])
        .actions(&[
            ME.activates(FOUNTAIN, 0),
            ME.tapped(PILGRIM, 0),
            ME.tapped(FOUNTAIN, 1),
            Resolve,
            ME.controls(CITIZEN, 1),
        ]),
    Scenario::new("Halo Fountain untaps two tapped creatures to draw a card")
        .permanents(
            P0,
            &[
                Permanent::new(FOUNTAIN),
                TAPPED_BEARS,
                TAPPED_BEARS,
                LAND,
                LAND,
            ],
        )
        .library(P0, &[SWAMP])
        .actions(&[
            ME.activates(FOUNTAIN, 1),
            ME.tapped(BEARS, 0),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    Scenario::new("Halo Fountain untaps fifteen tapped creatures to win the game")
        .permanents(
            P0,
            &[
                Permanent::new(FOUNTAIN),
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                TAPPED_BEARS,
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ],
        )
        .actions(&[
            ME.activates(FOUNTAIN, 2),
            ME.tapped(BEARS, 0),
            Resolve,
            wins(ME),
        ]),
];

/// "If mana from a Treasure was spent to activate this ability" ([CR 106.3]): "If mana is produced
/// by an ability, the source of that mana is the source of that ability". A copy of the ability was
/// never activated (see CR 707.10).
///
/// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
const FROM_A_TREASURE: &[Scenario] = &[
    Scenario::new("One mana from a Treasure puts a counter on Jetmir's Fixer")
        .interaction(&[MAKER])
        .graveyard(P0, &[MAKER])
        .permanents(
            P0,
            &[
                Permanent::new(FIXER),
                Permanent::new(MOUNTAIN),
                Permanent::token(TREASURE),
            ],
        )
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 1),
            ME.pt(FIXER, 3, 3),
        ]),
    Scenario::new("Mana from lands gives Jetmir's Fixer +1/+1")
        .battlefield(P0, &[FIXER, MOUNTAIN, FOREST])
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 0),
            ME.pt(FIXER, 3, 3),
        ]),
    Scenario::new("A copy of Jetmir's Fixer's ability had no mana from a Treasure spent on it")
        .interaction(&[JEWEL, MAKER])
        .graveyard(P0, &[MAKER])
        .permanents(
            P0,
            &[
                Permanent::new(FIXER),
                Permanent::new(JEWEL).transformed(),
                Permanent::new(MOUNTAIN),
                Permanent::token(TREASURE),
            ],
        )
        .actions(&[
            ME.activates(FIXER, 0),
            Resolve,
            stack(2),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 0),
            ME.pt(FIXER, 3, 3),
            Resolve,
            ME.counters(FIXER, CounterKind::PlusOne, 1),
            ME.pt(FIXER, 4, 4),
        ]),
];

/// "If exactly three colors of mana were spent to activate this ability".
const THREE_COLORS: &[Scenario] = &[
    Scenario::new("Three colors of mana put a counter on Paragon of Modernity")
        .battlefield(P0, &[PARAGON, MOUNTAIN, FOREST, PLAINS])
        .actions(&[
            ME.activates(PARAGON, 0),
            Resolve,
            ME.counters(PARAGON, CounterKind::PlusOne, 1),
            ME.pt(PARAGON, 3, 3),
        ]),
    Scenario::new("Two colors of mana give Paragon of Modernity +1/+1")
        .battlefield(P0, &[PARAGON, MOUNTAIN, MOUNTAIN, PLAINS])
        .actions(&[
            ME.activates(PARAGON, 0),
            Resolve,
            ME.counters(PARAGON, CounterKind::PlusOne, 0),
            ME.pt(PARAGON, 3, 3),
        ]),
];

/// "Spend only mana produced by Treasures to cast it this way" ([CR 118.9]): "Some spells have
/// alternative costs."
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
const ONLY_TREASURES: &[Scenario] =
    &[
        Scenario::new("Security Rhox is cast for {R}{G} with two Treasures beside two lands")
            .interaction(&[MAKER])
            .graveyard(P0, &[MAKER])
            .permanents(
                P0,
                &[
                    Permanent::new(MOUNTAIN),
                    Permanent::new(FOREST),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                ],
            )
            .hand(P0, &[RHOX])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: RHOX,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.controls(TREASURE, 0),
                ME.tapped(MOUNTAIN, 0),
                ME.tapped(FOREST, 0),
                Resolve,
                ME.controls(RHOX, 1),
            ]),
    ];

/// "Damage equal to the exiled card's power" ([CR 608.2h]): "the effect uses the object's last
/// known information", which is what the card was in the graveyard.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const EXILED_POWER: &[Scenario] = &[
    Scenario::new("Corpse Explosion deals damage equal to the power of the card it exiled")
        .interaction(&[GIANT])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[GIANT, BEARS])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[BEARS, FOREST])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.has(Zone::Exile, BEARS, 1),
            Resolve,
            THEM.controls(GIANT, 1),
            THEM.controls(BEARS, 0),
        ]),
    // In the graveyard its power is 2, for a land and a creature card. In exile it would be 1.
    Scenario::new("Corpse Explosion reads Tarmogoyf's power as it was in the graveyard")
        .interaction(&[GOYF])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[GOYF, FOREST])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.has(Zone::Exile, GOYF, 1),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Corpse Explosion asks which creature card to exile")
        .interaction(&[GIANT])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN])
        .battlefield(P1, &[GIANT, crate::props::PLANESWALKER.card])
        .hand(P0, &[EXPLOSION])
        .graveyard(P0, &[BEARS, GIANT])
        .actions(&[
            ME.casts(EXPLOSION),
            ME.chooses(DecisionKind::ChooseObject, GIANT),
            Resolve,
            THEM.controls(GIANT, 0),
            THEM.controls(crate::props::PLANESWALKER.card, 0),
        ]),
];

/// "When you do" after a payment of {X} ([CR 603.12]): the reflexive ability returns a card of
/// the mana value paid, and paying {0} is paying (see CR 118.5). The permanent it returns is
/// exiled if it would leave the battlefield, whatever becomes of its counter or of Isareth.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
const PAID_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Isareth returns the card of the mana value paid and exiles it as it leaves")
        .interaction(&[BOLT])
        .battlefield(P0, &[ISARETH, SWAMP, SWAMP])
        .graveyard(P0, &[GIANT, BEARS])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.passes(),
            THEM.passes(),
            ME.attacks_with(ISARETH),
            Resolve,
            ME.yes(),
            ME.x(2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ISARETH),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("A creature Isareth returned is exiled even without its corpse counter")
        .interaction(&[HEXMAGE, BOLT])
        .battlefield(P0, &[ISARETH, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[HEXMAGE, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.passes(),
            THEM.passes(),
            ME.attacks_with(ISARETH),
            Resolve,
            ME.yes(),
            ME.x(2),
            Resolve,
            ME.passes(),
            THEM.activates(HEXMAGE, 0),
            THEM.targets(BEARS),
            ME.controls(BEARS, 1),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("Isareth returns nothing when her controller declines to pay")
        .battlefield(P0, &[ISARETH, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.attacks_with(ISARETH),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Paying zero for Isareth returns a creature card with mana value zero")
        .battlefield(P0, &[ISARETH, SWAMP])
        .graveyard(P0, &[BEARS, THOPTER])
        .actions(&[
            ME.attacks_with(ISARETH),
            Resolve,
            ME.yes(),
            ME.x(0),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Grafdigger's Cage keeps the card Isareth targets in the graveyard")
        .interaction(&[CAGE])
        .battlefield(P0, &[ISARETH, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[CAGE])
        .actions(&[
            ME.attacks_with(ISARETH),
            Resolve,
            ME.yes(),
            ME.x(2),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Isareth returns nothing when the target is exiled before her trigger resolves")
        .interaction(&[OOZE])
        .battlefield(P0, &[ISARETH, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[OOZE, FOREST])
        .actions(&[
            THEM.passes(),
            THEM.passes(),
            ME.attacks_with(ISARETH),
            Resolve,
            ME.yes(),
            ME.x(2),
            THEM.activates(OOZE, 0),
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    two_payments(
        "A copy of Isareth's attack trigger paid with one and then two returns both",
        &TWO_THEN_AFTER_ONE,
    ),
    two_payments(
        "A copy of Isareth's attack trigger paid with two and then one returns both",
        &ONE_THEN_AFTER_TWO,
    ),
];

const TWO_THEN_AFTER_ONE: [Action; 14] = copied_attack(1, LIONS, 2, BEARS);
const ONE_THEN_AFTER_TWO: [Action; 14] = copied_attack(2, BEARS, 1, LIONS);

/// Isareth's attack trigger copied by Strionic Resonator, so that each of the two asks for its
/// own payment and each "when you do" keeps its own.
const fn copied_attack(
    first: u8,
    first_back: &'static str,
    second: u8,
    second_back: &'static str,
) -> [Action; 14] {
    [
        ME.attacks_with(ISARETH),
        ME.activates(RESONATOR, 0),
        Resolve,
        Resolve,
        ME.yes(),
        ME.x(first),
        Resolve,
        ME.controls(first_back, 1),
        ME.controls(second_back, 0),
        Resolve,
        ME.yes(),
        ME.x(second),
        Resolve,
        ME.controls(second_back, 1),
    ]
}

const fn two_payments(name: &'static str, actions: &'static [Action]) -> Scenario {
    Scenario::new(name)
        .interaction(&[RESONATOR, LIONS])
        .battlefield(P0, &[ISARETH, RESONATOR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, LIONS])
        .actions(actions)
}

/// "When a creature is put onto the battlefield this way" ([CR 603.12]): the reflexive ability
/// chooses its target once the card is on the battlefield, and reads the creature's power as it
/// last existed if it has left (see CR 608.2h).
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
const PUT_THIS_WAY: &[Scenario] = &[
    Scenario::new("The creature Vivien's Invocation puts in deals damage equal to its power")
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[INVOCATION])
        .library(P0, &[SWAMP, GIANT, THOPTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(INVOCATION),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ChooseObject, GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Vivien's Invocation deals the damage of a creature that has left")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[INVOCATION])
        .library(P0, &[SWAMP, GIANT, THOPTER])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(INVOCATION),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ChooseObject, GIANT),
            THEM.casts(BOLT),
            THEM.targets(GIANT),
            Resolve,
            ME.has(Zone::Graveyard, GIANT, 1),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Vivien's Invocation deals no damage when its controller takes nothing")
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[INVOCATION])
        .library(P0, &[SWAMP, GIANT, THOPTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(INVOCATION),
            Resolve,
            ME.no(),
            THEM.controls(BEARS, 1),
            ME.has(Zone::Library, GIANT, 1),
        ]),
    Scenario::new("Grafdigger's Cage keeps Vivien's Invocation from triggering")
        .interaction(&[CAGE, ILLUSION])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[INVOCATION])
        .library(P0, &[SWAMP, GIANT, THOPTER])
        .battlefield(P1, &[ILLUSION, CAGE])
        .actions(&[
            ME.casts(INVOCATION),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::ChooseObject, GIANT),
            THEM.controls(ILLUSION, 1),
            ME.has(Zone::Library, GIANT, 1),
        ]),
];

/// "If the discarded card was a Zombie card" asks what the card was in the hand ([CR 608.2h]): "if
/// it's no longer in that zone, ... the effect uses the object's last known information." Where the
/// card went, and whether it is still there, changes nothing.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const DISCARDED_KIND: &[Scenario] = &[
    Scenario::new("Necromancer's Stockpile makes a tapped Zombie for a discarded Zombie card")
        .interaction(&[CORPSE])
        .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP])
        .hand(P0, &[CORPSE])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            ME.has(Zone::Graveyard, CORPSE, 1),
            ME.has(Zone::Hand, PLAINS, 0),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
            ME.controls(ZOMBIE, 1),
            ME.tapped(ZOMBIE, 1),
        ]),
    Scenario::new(
        "Necromancer's Stockpile only draws a card for a discarded creature of another type",
    )
    .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP])
    .hand(P0, &[BEARS])
    .library(P0, &[PLAINS])
    .actions(&[
        ME.activates(STOCKPILE, 0),
        Resolve,
        ME.has(Zone::Hand, PLAINS, 1),
        ME.controls(ZOMBIE, 0),
    ]),
    Scenario::new("Necromancer's Stockpile offers only the creature cards of the hand to discard")
        .interaction(&[CORPSE])
        .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP])
        .hand(P0, &[FOREST, CORPSE, BEARS])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, CORPSE),
            ME.has(Zone::Hand, BEARS, 1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new(
        "Two waiting activations of Necromancer's Stockpile each remember their own discard",
    )
    .interaction(&[CORPSE])
    .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP, SWAMP, SWAMP])
    .hand(P0, &[CORPSE, BEARS])
    .library(P0, &[PLAINS, PLAINS])
    .actions(&[
        ME.activates(STOCKPILE, 0),
        ME.chooses(DecisionKind::ChooseObject, CORPSE),
        ME.activates(STOCKPILE, 0),
        stack(2),
        Resolve,
        ME.controls(ZOMBIE, 0),
        Resolve,
        ME.controls(ZOMBIE, 1),
    ]),
    // Changeling works in every zone (see CR 702.73a).
    Scenario::new("A discarded changeling card was a Zombie card for Necromancer's Stockpile")
        .interaction(&[CHANGELING])
        .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP])
        .hand(P0, &[CHANGELING])
        .actions(&[ME.activates(STOCKPILE, 0), Resolve, ME.controls(ZOMBIE, 1)]),
    Scenario::new("Necromancer's Stockpile reads a discarded Zombie card that was exiled instead")
        .interaction(&[CORPSE, RIP])
        .battlefield(P0, &[STOCKPILE, RIP, SWAMP, SWAMP])
        .hand(P0, &[CORPSE])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            ME.has(Zone::Exile, CORPSE, 1),
            Resolve,
            ME.controls(ZOMBIE, 1),
            ME.tapped(ZOMBIE, 1),
        ]),
    Scenario::new("Necromancer's Stockpile reads a discarded Zombie card that left the graveyard")
        .interaction(&[CORPSE, CREMATE])
        .battlefield(P0, &[STOCKPILE, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[CORPSE, CREMATE])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            ME.casts(CREMATE),
            Resolve,
            ME.has(Zone::Exile, CORPSE, 1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new("A copy of Necromancer's Stockpile's ability reads the same discarded card")
        .interaction(&[JEWEL, CORPSE])
        .permanents(
            P0,
            &[
                Permanent::new(STOCKPILE),
                Permanent::new(JEWEL).transformed(),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[CORPSE])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(ZOMBIE, 1),
            Resolve,
            ME.controls(ZOMBIE, 2),
        ]),
    // The copy trigger is still on the stack when the ability it copies is countered.
    Scenario::new("A copy of Necromancer's Stockpile's countered ability reads the discarded card")
        .interaction(&[JEWEL, CORPSE, STIFLE])
        .permanents(
            P0,
            &[
                Permanent::new(STOCKPILE),
                Permanent::new(JEWEL).transformed(),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[CORPSE])
        .library(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(STOCKPILE, 0),
            stack(2),
            THEM.casts(STIFLE),
            THEM.targets(STOCKPILE),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.has(Zone::Graveyard, STIFLE, 1),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new(
        "The player who took Necromancer's Stockpile discards, draws and gets the Zombie",
    )
    .seats(3)
    .interaction(&[CORPSE, STEAL])
    .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
    .battlefield(P1, &[STOCKPILE])
    .hand(P0, &[STEAL, CORPSE])
    .hand(P1, &[BEARS])
    .library(P0, &[PLAINS])
    .actions(&[
        ME.casts(STEAL),
        Resolve,
        ME.controls(STOCKPILE, 1),
        ME.activates(STOCKPILE, 0),
        ME.has(Zone::Graveyard, CORPSE, 1),
        Resolve,
        ME.has(Zone::Hand, PLAINS, 1),
        ME.controls(ZOMBIE, 1),
        THEM.controls(ZOMBIE, 0),
        THEM.has(Zone::Hand, BEARS, 1),
        Player(P2).controls(ZOMBIE, 0),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FOUNTAIN, UNTAPS),
    (FIXER, FROM_A_TREASURE),
    (PARAGON, THREE_COLORS),
    (RHOX, ONLY_TREASURES),
    (EXPLOSION, EXILED_POWER),
    (ISARETH, PAID_MANA_VALUE),
    (INVOCATION, PUT_THIS_WAY),
    (STOCKPILE, DISCARDED_KIND),
];
