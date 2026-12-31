// Generated from the card store by `just card header`: notes go below the end marker.
//! Merseine {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! This Aura enters with three net counters on it.
//! Enchanted creature doesn't untap during its controller's untap step if this Aura has a net
//! counter on it.
//! Pay enchanted creature's mana cost: Remove a net counter from this Aura. Only the controller of
//! the enchanted creature may activate this ability.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Merseine
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Net,
            &Amount::Fixed(3),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::Net),
        )),
        // "You" is the player who activates it, whoever controls the Aura.
        Ability::activated(Cost::part(&CostPart::ManaCostOf(&Objects::AttachedTo)))
            .any_player()
            .only_if(&Condition::Is(Objects::AttachedTo, yours()))
            .effect(&remove_counters(this(), CounterKind::Net, 1)),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::Name), (3, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MERSEINE: &str = Card::Merseine;
    const ISLANDS: &[&str] = &[Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        // Only the controller of the creature may pay, with its colored mana.
        Scenario::new("the creature's controller pays its mana cost to remove a net counter")
            .battlefield(P0, ISLANDS)
            .battlefield(P1, &[Prop::GreenCreature, Card::Forest, Card::Island])
            .hand(P0, &[MERSEINE])
            .actions(&[
                ME.casts(MERSEINE),
                Resolve,
                ME.counters(MERSEINE, CounterKind::Net, 3),
                ME.can_activate(MERSEINE, false),
                ME.passes(),
                THEM.activates(MERSEINE, 3),
                ME.counters(MERSEINE, CounterKind::Net, 2),
            ]),
        Scenario::new("the mana cost is paid with its colored mana")
            .battlefield(P0, ISLANDS)
            .battlefield(P1, &[Prop::GreenCreature, Card::Island, Card::Island])
            .hand(P0, &[MERSEINE])
            .actions(&[
                ME.casts(MERSEINE),
                Resolve,
                ME.passes(),
                THEM.can_activate(MERSEINE, false),
            ]),
        // {0} can be paid as often as the player likes, and with no counter left the creature untaps.
        Scenario::new("a mana cost of {0} is paid three times and the creature untaps")
            .battlefield(P0, ISLANDS)
            .permanents(P1, &[Permanent::new(Prop::ColorlessCreature).tapped()])
            .hand(P0, &[MERSEINE])
            .actions(&[
                ME.casts(MERSEINE),
                Resolve,
                ME.passes(),
                THEM.activates(MERSEINE, 3),
                Resolve,
                ME.passes(),
                THEM.activates(MERSEINE, 3),
                Resolve,
                ME.passes(),
                THEM.activates(MERSEINE, 3),
                Resolve,
                ME.counters(MERSEINE, CounterKind::Net, 0),
                ME.controls(MERSEINE, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped(Prop::ColorlessCreature, 0),
            ]),
        // The token needs a card of the setup that creates it.
        Scenario::new("a token has no mana cost to pay and stays tapped")
            .interaction(&[Card::FeastOrFamine])
            .graveyard(P1, &[Card::FeastOrFamine])
            .battlefield(P0, ISLANDS)
            .battlefield(P1, &[Card::Swamp, Card::Swamp])
            .permanents(P1, &[Permanent::token("Zombie Token").tapped()])
            .hand(P0, &[MERSEINE])
            .actions(&[
                ME.casts(MERSEINE),
                Resolve,
                ME.passes(),
                THEM.can_activate(MERSEINE, false),
                advance_to(2, TurnStep::Upkeep),
                THEM.tapped("Zombie Token", 1),
            ]),
        // Its controller can enchant only the copy. The cost is {G}, that of the copy, though the creature leaves while it is paid (see CR 601.2f).
        Scenario::new("the cost stays that of a Clone sacrificed to pay it")
            .interaction(&[Card::Clone, Card::PhyrexianAltar, Card::GladecoverScout])
            .battlefield(P0, &[Card::Island; 8])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::PhyrexianAltar),
                    Permanent::new(Card::Forest),
                ],
            )
            .battlefield(P1, &[Card::GladecoverScout])
            .hand(P0, &[Card::Clone, MERSEINE])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(Card::GladecoverScout),
                ME.casts(MERSEINE),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Resolve,
                ME.activates(MERSEINE, 3),
                ME.answers(
                    DecisionKind::PaymentPlan,
                    Pick::Card {
                        card: Card::PhyrexianAltar,
                    },
                ),
                ME.chooses_color(Colors::GREEN),
                ME.has(Zone::Graveyard, Card::Clone, 1),
                ME.tapped(Card::Forest, 0),
            ]),
        Scenario::new("an embalmed creature has no mana cost to pay")
            .interaction(&[Card::SacredCat])
            .battlefield(P0, ISLANDS)
            .permanents(
                P0,
                &[Permanent::new(Card::Plains), Permanent::new(Card::Plains)],
            )
            .graveyard(P0, &[Card::SacredCat])
            .hand(P0, &[MERSEINE])
            .actions(&[
                ME.activates(Card::SacredCat, 0),
                Resolve,
                ME.casts(MERSEINE),
                Resolve,
                ME.controls(MERSEINE, 1),
                ME.can_activate(MERSEINE, false),
            ]),
    ];
}
