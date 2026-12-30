// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowhenge Overlord {4}{G}{G}
//! Creature — Wolf, 4/4
//!
//! Flash
//! At the beginning of your upkeep, for each creature you control that's a Wolf or a Werewolf,
//! create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hollowhenge Overlord
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::HollowhengeOverlord
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &WOLF,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVERLORD: &str = Card::HollowhengeOverlord;
    const BOTH: &str = Card::UniversalAutomaton;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature that is a Wolf and a Werewolf counts once")
            .interaction(&[BOTH])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[OVERLORD, BOTH, WOLF, BEAR])
            .battlefield(P1, &[WOLF])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.controls("Wolf Token", 3),
                THEM.controls("Wolf Token", 0),
            ]),
        Scenario::new("The second of two counts the Wolves the first one made")
            .battlefield(P1, &[OVERLORD, OVERLORD])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                stack(2),
                Resolve,
                THEM.controls("Wolf Token", 2),
                Resolve,
                THEM.controls("Wolf Token", 6),
                ME.controls("Wolf Token", 0),
            ]),
    ];
}
