// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri, Chaos Bringer {2}{R}{G}
//! Legendary Planeswalker — Domri, loyalty 5
//!
//! +1: Add {R} or {G}. If that mana is spent on a creature spell, it gains riot. (It enters with
//! your choice of a +1/+1 counter or haste.)
//! −3: Look at the top four cards of your library. You may reveal up to two creature cards from
//! among them and put them into your hand. Put the rest on the bottom of your library in a random
//! order.
//! −8: You get an emblem with "At the beginning of each end step, create a 4/4 red and green Beast
//! creature token with trample."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Domri, Chaos Bringer
static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();
pub static EMBLEM: CardDef = card(
    "Domri, Chaos Bringer Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::End,
        Players::EachPlayer,
    ))
    .effect(&create_tokens(you(), &BEAST, 1))])],
)
.creating(&[&BEAST]);

static RIOT_FOR_CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Gains {
        spells: creature(),
        modifications: &[Modification::grant(0)],
        duration: Duration::Indefinite,
    }),
};

pub static CARD: CardDef = Printed::DomriChaosBringer
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&add_restricted_mana_of_one_of(
            you(),
            Colors::RED.union(Colors::GREEN),
            Amount::Fixed(1),
            &RIOT_FOR_CREATURES,
        )),
        Ability::activated(Cost::loyalty(-3)).effect(&dig_choose(
            you(),
            4,
            &Choose {
                count: 2,
                up_to: true,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .grants(&[Ability::riot()])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn with_domri(title: &'static str) -> Scenario {
        Scenario::new(title)
            .hand(P0, &[Prop::GreenCreature])
            .battlefield(P0, &[Card::DomriChaosBringer, Card::Forest])
    }

    pub const SCENARIOS: &[Scenario] = &[
        with_domri("a creature spell Domri's mana paid for may enter with a +1/+1 counter")
            .actions(&[
                ME.activates(Card::DomriChaosBringer, 0),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.yes(),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
        with_domri("a creature spell Domri's mana paid for has haste without the counter").actions(
            &[
                ME.activates(Card::DomriChaosBringer, 0),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.no(),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ],
        ),
        Scenario::new("a creature spell paid for with other mana gains no riot")
            .hand(P0, &[Prop::GreenCreature])
            .battlefield(P0, &[Card::DomriChaosBringer, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
