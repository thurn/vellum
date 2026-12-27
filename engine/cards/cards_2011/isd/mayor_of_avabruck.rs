// Generated from the card store by `just card header`: notes go below the end marker.
//! Mayor of Avabruck {1}{G}
//! Creature — Human Advisor Werewolf, 1/1
//!
//! Other Human creatures you control get +1/+1.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Howlpack Alpha
//! Creature — Werewolf, 3/3
//!
//! Each other creature you control that's a Werewolf or a Wolf gets +1/+1.
//! At the beginning of your end step, create a 2/2 green Wolf creature token.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mayor of Avabruck // Howlpack Alpha
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = card_with_shape(
    Card::MayorOfAvabruck,
    PrintedShape::MayorOfAvabruck,
    &[
        Printed::MayorOfAvabruck.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Human),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::HowlpackAlpha.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Werewolf),
                        Filter::Subtype(Subtype::Wolf),
                    ]),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
                you(),
                &WOLF,
                1,
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&transform(this())),
        ]),
    ],
)
.creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
