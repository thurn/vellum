// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightpack Ambusher {2}{G}{G}
//! Creature — Wolf, 4/4
//!
//! Flash
//! Other Wolves and Werewolves you control get +1/+1.
//! At the beginning of your end step, if you didn't cast a spell this turn, create a 2/2 green Wolf
//! creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nightpack Ambusher
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::NightpackAmbusher
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Subtype(Subtype::Werewolf),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
