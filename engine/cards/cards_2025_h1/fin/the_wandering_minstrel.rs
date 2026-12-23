// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wandering Minstrel {G}{U}
//! Legendary Creature — Human Bard, 1/3
//!
//! Lands you control enter untapped.
//! The Minstrel's Ballad — At the beginning of combat on your turn, if you control five or more
//! Towns, create a 2/2 Elemental creature token that's all colors.
//! {3}{W}{U}{B}{R}{G}: Other creatures you control get +X/+X until end of turn, where X is the
//! number of Towns you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Wandering Minstrel
static ELEMENTAL: CardDef = Token::ElementalToken.card();

const TOWNS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Town),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::TheWanderingMinstrel
    .abilities(&[
        Ability::replacing(&Replacement::enter_untapped(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                TOWNS,
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::activated(Cost::mana(mana("{3}{W}{U}{B}{R}{G}"))).effect(&modify(
            Objects::Other(&permanents(creature_you_control())),
            &[Modification::plus_pt_by(&TOWNS, &TOWNS)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "The Minstrel's Ballad")])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINSTREL: &str = Card::TheWanderingMinstrel;
    const TOWN: &str = Card::CapitalCity;
    const ELEMENTAL_TOKEN: &str = "Elemental Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Minstrel's Ballad makes an Elemental on each of its controller's turns")
            .interaction(&[TOWN])
            .battlefield(P0, &[MINSTREL, TOWN, TOWN, TOWN, TOWN, TOWN])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.controls(ELEMENTAL_TOKEN, 1),
                ME.token_pt(ELEMENTAL_TOKEN, 2, 2),
                ME.colored(Zone::Battlefield, ELEMENTAL_TOKEN, Colors::ALL),
                THEM.controls(ELEMENTAL_TOKEN, 0),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                stack(0),
                advance_to(3, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.controls(ELEMENTAL_TOKEN, 2),
            ]),
        Scenario::new("The Minstrel's Ballad does nothing with four Towns")
            .interaction(&[TOWN])
            .battlefield(P0, &[MINSTREL, TOWN, TOWN, TOWN, TOWN])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(0),
                ME.controls(ELEMENTAL_TOKEN, 0),
            ]),
    ];
}
