//! Creatures that crewed or saddled a permanent this turn: the ones a card names
//! ([`vellum_card::Filter::CrewedOrSaddledThisThisTurn`]), how many crewed a Vehicle
//! ([`vellum_card::PaidAmount::CrewersThisTurn`]), and a creature tapped past the power that a crew or
//! saddle cost asks ([CR 702.122a], [CR 702.171a]).
//!
//! [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
//! [CR 702.171a]: https://yawgatog.com/resources/magic-rules/#R702171a

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// "Put a +1/+1 counter on target creature that saddled it this turn." Saddle 3.
const BEAVER: &str = names::GIANT_BEAVER;
/// "You may return any number of creatures that saddled it this turn to their owner's hand."
/// Saddle 1.
const POSSUM: &str = names::RAMBLING_POSSUM;
/// "You may sacrifice a creature that saddled it this turn." Saddle 1.
const GITROG: &str = names::THE_GITROG_RAVENOUS_RIDE;
/// "Create a Treasure token for each creature that crewed it this turn." Crew 1, once each turn.
const TRAIN: &str = names::LUXURIOUS_LOCOMOTIVE;
/// "Exile it and up to one creature that saddled it this turn, then return those cards."
/// Saddle 1.
const FORTUNE: &str = names::FORTUNE_LOYAL_STEED;
/// "Choose a nonlegendary creature that saddled it this turn and create a tapped and attacking token
/// that's a copy of it. Sacrifice that token at the beginning of the next end step. Repeat this
/// process once." Saddle 1.
const CALAMITY: &str = names::CALAMITY_GALLOPING_INFERNO;
/// "Target creature that crewed it this turn explores." Crew 1.
const SCHOONER: &str = names::SUBTERRANEAN_SCHOONER;
/// The saddle ability of each Mount but Fortune, after its attack trigger.
const SADDLE: u8 = 1;
const FORTUNE_SADDLE: u8 = 2;
const CREW: u8 = 1;
/// "Put a +1/+1 counter on target creature that crewed it this turn. Then if that creature is a
/// Mutant, Ninja, or Turtle, double the number of +1/+1 counters on it." Crew 1.
const VAN: &str = names::TURTLE_VAN;
/// A 1/1 that is a Mutant, a Ninja and a Turtle.
const LEONARDO: &str = names::LEONARDO_CUTTING_EDGE;
/// "Untap target permanent and gain control of it until end of turn." {3}{R}{R}.
const SEIZING: &str = names::WORD_OF_SEIZING;
const MOUNTAIN: &str = names::MOUNTAIN;

/// A 3/3, a 3/1 and a 2/1.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const ELK: &str = props::VANILLA.card;
/// "Return target nonland permanent to its owner's hand", or a spell.
const BOUNCE: &str = props::REMOVAL.card;
/// "Exile target nontoken permanent, then return it to the battlefield under its owner's control."
const FLICKER: &str = names::FLICKER;
const PLAINS: &str = names::PLAINS;
/// "Sacrifice this enchantment: Return target creature to its owner's hand." It costs no mana, since
/// `XMage` might pay with a Treasure or a land, whichever it picks.
const SEAL: &str = names::SEAL_OF_REMOVAL;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const TREASURE: &str = "Treasure Token";

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
/// Taps this creature for the crew or saddle cost, while power is still to pay.
const fn taps(card: &'static str) -> Action {
    ME.chooses(DecisionKind::ChooseObject, card)
}

const COUNTERS: &[Scenario] = &[
    Scenario::new("Giant Beaver's counter goes on the creature that saddled it")
        .battlefield(P0, &[BEAVER, WOLF, ELK])
        .actions(&[
            ME.activates(BEAVER, SADDLE),
            taps(WOLF),
            ME.done_picking(),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(BEAVER),
            ME.done_attacking(),
            // The Elk saddled nothing, so the Wolf is the only legal target.
            stack(1),
            Resolve,
            ME.counters(WOLF, CounterKind::PlusOne, 1),
            ME.counters(ELK, CounterKind::PlusOne, 0),
        ]),
    // CR 702.171a: "Tap any number of other untapped creatures you control with total power N or
    // greater". The Wolf's 3 power is enough, and the Elk saddles Giant Beaver too.
    Scenario::new("a creature tapped past Giant Beaver's saddle cost saddled it too")
        .battlefield(P0, &[BEAVER, WOLF, ELK])
        .actions(&[
            ME.activates(BEAVER, SADDLE),
            taps(WOLF),
            ME.picks_up_to(ELK),
            ME.tapped(WOLF, 1),
            ME.tapped(ELK, 1),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(BEAVER),
            ME.targets(ELK),
            Resolve,
            ME.counters(ELK, CounterKind::PlusOne, 1),
        ]),
    // CR 113.7a: the ability exists independently of its source, whose saddlers stay legal
    // targets.
    Scenario::new("Giant Beaver returned to hand still puts the counter on what saddled it")
        .battlefield(P0, &[BEAVER, WOLF])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOUNCE])
        .actions(&[
            ME.activates(BEAVER, SADDLE),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEAVER),
            stack(1),
            THEM.casts(BOUNCE),
            THEM.targets(BEAVER),
            Resolve,
            ME.has(Zone::Hand, BEAVER, 1),
            ME.counters(WOLF, CounterKind::PlusOne, 1),
        ]),
    // CR 400.7: the creature that returns is a new object, which saddled nothing. The ability has
    // no legal target and leaves the stack.
    Scenario::new("a creature that saddled Giant Beaver, left and returned is no target")
        .interaction(&[FLICKER])
        .battlefield(P0, &[BEAVER, WOLF, PLAINS, PLAINS])
        .hand(P0, &[FLICKER])
        .actions(&[
            ME.activates(BEAVER, SADDLE),
            Resolve,
            ME.casts(FLICKER),
            ME.targets(WOLF),
            Resolve,
            ME.tapped(WOLF, 0),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(BEAVER),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.counters(WOLF, CounterKind::PlusOne, 0),
        ]),
];

const RETURNED: &[Scenario] = &[
    Scenario::new("Rambling Possum returns two creatures that saddled it")
        .battlefield(P0, &[POSSUM, WOLF, ELK, SPIRIT])
        .actions(&[
            ME.activates(POSSUM, SADDLE),
            taps(WOLF),
            ME.picks_up_to(ELK),
            ME.done_picking(),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(POSSUM),
            ME.done_attacking(),
            Resolve,
            ME.picks_up_to(WOLF),
            ME.picks_up_to(ELK),
            ME.pt(POSSUM, 4, 5),
            ME.has(Zone::Hand, WOLF, 1),
            ME.has(Zone::Hand, ELK, 1),
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("Rambling Possum may return none of the creatures that saddled it")
        .battlefield(P0, &[POSSUM, WOLF, ISLAND, ISLAND, ISLAND])
        // An instant to cast keeps the priority with its player.
        .hand(P0, &[BOUNCE])
        .actions(&[
            ME.activates(POSSUM, SADDLE),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(POSSUM),
            Resolve,
            ME.done_picking(),
            ME.pt(POSSUM, 4, 5),
            ME.controls(WOLF, 1),
        ]),
];

const SACRIFICED: &[Scenario] =
    &[
        Scenario::new("The Gitrog sacrifices what saddled it, draws its power and puts lands")
            .battlefield(P0, &[GITROG, ELK, WOLF])
            .library(P0, &[FOREST, FOREST, ISLAND])
            .actions(&[
                ME.activates(GITROG, SADDLE),
                taps(ELK),
                ME.done_picking(),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(GITROG),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(14),
                stack(1),
                Resolve,
                // The Wolf didn't saddle it, so the Elk is the only creature offered.
                ME.yes(),
                ME.has(Zone::Graveyard, ELK, 1),
                ME.picks_up_to(FOREST),
                ME.picks_up_to(FOREST),
                ME.controls(FOREST, 2),
                ME.tapped(FOREST, 2),
                ME.controls(WOLF, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];

const CREWED: &[Scenario] = &[
    // CR 702.122a: "Tap any number of other untapped creatures you control with total power N or
    // greater". Crew 1 is paid by either creature, and both are tapped for it.
    Scenario::new("Luxurious Locomotive makes a Treasure for each of two creatures")
        .battlefield(P0, &[TRAIN, WOLF, ELK])
        .actions(&[
            ME.activates(TRAIN, CREW),
            taps(WOLF),
            ME.picks_up_to(ELK),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(TRAIN),
            Resolve,
            ME.controls(TREASURE, 2),
            ME.tapped(TREASURE, 0),
        ]),
    Scenario::new("Luxurious Locomotive crewed by one of two creatures makes one Treasure")
        .battlefield(P0, &[TRAIN, WOLF, ELK])
        .actions(&[
            ME.activates(TRAIN, CREW),
            taps(ELK),
            ME.done_picking(),
            ME.tapped(WOLF, 0),
            Resolve,
            ME.can_activate(TRAIN, false),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(TRAIN),
            ME.done_attacking(),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    // CR 608.2i: the creature need not still be on the battlefield.
    Scenario::new("a creature that crewed Luxurious Locomotive and left still counts")
        .interaction(&[SEAL])
        .battlefield(P0, &[TRAIN, WOLF])
        .battlefield(P1, &[SEAL])
        .actions(&[
            ME.activates(TRAIN, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(TRAIN),
            stack(1),
            THEM.activates(SEAL, 0),
            THEM.targets(WOLF),
            Resolve,
            ME.has(Zone::Hand, WOLF, 1),
            ME.controls(TREASURE, 1),
        ]),
    // CR 608.2h: the Vehicle's last known information says how many crewed it.
    Scenario::new("Luxurious Locomotive returned to hand still counts what crewed it")
        .interaction(&[SEAL])
        .battlefield(P0, &[TRAIN, WOLF])
        .battlefield(P1, &[SEAL])
        .actions(&[
            ME.activates(TRAIN, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(TRAIN),
            stack(1),
            THEM.activates(SEAL, 0),
            THEM.targets(TRAIN),
            Resolve,
            ME.has(Zone::Hand, TRAIN, 1),
            ME.controls(TREASURE, 1),
        ]),
];

const RETURNED_TOGETHER: &[Scenario] = &[
    Scenario::new("Fortune and the creature that saddled it leave and return at end of combat")
        .battlefield(P0, &[FORTUNE, WOLF])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.activates(FORTUNE, FORTUNE_SADDLE),
            Resolve,
            ME.tapped(WOLF, 1),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(FORTUNE),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            stack(1),
            Resolve,
            // The Wolf is the only creature that saddled it.
            ME.yes(),
            ME.controls(WOLF, 1),
            ME.tapped(WOLF, 0),
            ME.controls(FORTUNE, 1),
            ME.tapped(FORTUNE, 0),
        ]),
    Scenario::new("Fortune may leave and return alone at end of combat")
        .battlefield(P0, &[FORTUNE, WOLF])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.activates(FORTUNE, FORTUNE_SADDLE),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(FORTUNE),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            Resolve,
            ME.no(),
            ME.tapped(WOLF, 1),
            ME.tapped(FORTUNE, 0),
        ]),
];

const COPIED_TWICE: &[Scenario] = &[
    Scenario::new("Calamity copies the one creature that saddled it twice and sacrifices both")
        .battlefield(P0, &[CALAMITY, WOLF])
        .actions(&[
            ME.activates(CALAMITY, SADDLE),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(CALAMITY),
            Resolve,
            ME.controls(WOLF, 3),
            ME.tapped(WOLF, 3),
            ME.attacking(WOLF, 2),
            advance_to(1, TurnStep::End),
            // Calamity's 4 and the 3 of each copy.
            THEM.life(10),
            stack(2),
            Resolve,
            ME.controls(WOLF, 2),
            Resolve,
            ME.controls(WOLF, 1),
        ]),
    Scenario::new("Calamity's controller chooses again for the second copy")
        .battlefield(P0, &[CALAMITY, WOLF, ELK])
        .actions(&[
            ME.activates(CALAMITY, SADDLE),
            taps(WOLF),
            ME.picks_up_to(ELK),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(CALAMITY),
            Resolve,
            ME.picks(WOLF),
            ME.picks(ELK),
            ME.controls(WOLF, 2),
            ME.controls(ELK, 2),
            advance_to(1, TurnStep::CombatDamage),
            // Calamity's 4, the Wolf copy's 3 and the Elk copy's 2.
            THEM.life(11),
        ]),
    // "If an effect attempts to do something impossible, it does only as much as possible"
    // (CR 609.3): with nothing to choose there is no token, and nothing waits for the end step.
    Scenario::new("Calamity saddled by a legendary creature alone copies nothing")
        .interaction(&[FORTUNE])
        .battlefield(P0, &[CALAMITY, FORTUNE])
        .actions(&[
            ME.activates(CALAMITY, SADDLE),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(CALAMITY),
            stack(1),
            Resolve,
            ME.controls(FORTUNE, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.life(16),
        ]),
];

/// "Whenever this Vehicle attacks, target creature that crewed it this turn explores."
const CREW_EXPLORES: &[Scenario] = &[
    Scenario::new("the creature that crewed the Vehicle explores a land into the hand")
        .battlefield(P0, &[SCHOONER, WOLF, ELK])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.activates(SCHOONER, CREW),
            taps(ELK),
            ME.done_picking(),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SCHOONER),
            ME.done_attacking(),
            // The Wolf crewed nothing, so the Elk is the only legal target.
            stack(1),
            Resolve,
            ME.has(Zone::Hand, FOREST, 1),
            ME.counters(ELK, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("the creature that crewed the Vehicle grows when it explores no land")
        .battlefield(P0, &[SCHOONER, ELK])
        .library(P0, &[WOLF, ISLAND])
        .actions(&[
            ME.activates(SCHOONER, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(SCHOONER),
            Resolve,
            ME.yes(),
            ME.counters(ELK, CounterKind::PlusOne, 1),
            ME.counters(SCHOONER, CounterKind::PlusOne, 0),
            ME.has(Zone::Graveyard, WOLF, 1),
        ]),
];

/// "Target creature that crewed it this turn" ([`vellum_card::Filter::CrewedThisThisTurn`]).
const CREW_GROWS: &[Scenario] = &[
    // The creature has three of the kinds that Turtle Van asks about, and its counters double once.
    Scenario::new("Turtle Van doubles the counters of a Mutant Ninja Turtle once")
        .interaction(&[LEONARDO])
        .battlefield(P0, &[VAN, LEONARDO])
        .actions(&[
            ME.activates(VAN, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAN),
            stack(1),
            Resolve,
            ME.counters(LEONARDO, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Turtle Van's counter goes on the creature that crewed it and is not doubled")
        .battlefield(P0, &[VAN, WOLF, ELK])
        .actions(&[
            ME.activates(VAN, CREW),
            taps(WOLF),
            ME.done_picking(),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAN),
            ME.done_attacking(),
            // The Elk crewed nothing, so the Wolf is the only legal target.
            stack(1),
            Resolve,
            ME.counters(WOLF, CounterKind::PlusOne, 1),
            ME.counters(ELK, CounterKind::PlusOne, 0),
        ]),
    // CR 400.7: the creature that returns is a new object, which crewed nothing.
    Scenario::new("a creature that crewed Turtle Van, left and returned is no target")
        .interaction(&[FLICKER])
        .battlefield(P0, &[VAN, WOLF, PLAINS, PLAINS])
        .hand(P0, &[FLICKER])
        .actions(&[
            ME.activates(VAN, CREW),
            Resolve,
            ME.casts(FLICKER),
            ME.targets(WOLF),
            Resolve,
            ME.tapped(WOLF, 0),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAN),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.counters(WOLF, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("a creature that crewed Turtle Van and was stolen since is still its target")
        .interaction(&[SEIZING])
        .battlefield(P0, &[VAN, WOLF])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SEIZING])
        .actions(&[
            ME.activates(VAN, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            THEM.casts(SEIZING),
            // Nobody can respond to a spell with split second, so it resolves at once.
            THEM.targets(WOLF),
            THEM.controls(WOLF, 1),
            ME.attacks_with(VAN),
            stack(1),
            Resolve,
            THEM.counters(WOLF, CounterKind::PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BEAVER, COUNTERS),
    (SCHOONER, CREW_EXPLORES),
    (VAN, CREW_GROWS),
    (POSSUM, RETURNED),
    (GITROG, SACRIFICED),
    (TRAIN, CREWED),
    (FORTUNE, RETURNED_TOGETHER),
    (CALAMITY, COPIED_TWICE),
];
