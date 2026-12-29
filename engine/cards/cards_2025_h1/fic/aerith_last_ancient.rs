// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerith, Last Ancient {2}{G}{W}
//! Legendary Creature — Human Cleric Druid, 3/5
//!
//! Lifelink
//! Raise — At the beginning of your end step, if you gained life this turn, return target creature
//! card from your graveyard to your hand. If you gained 7 or more life this turn, return that card
//! to the battlefield instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerithLastAncient
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&if_else(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                &return_to_battlefield(target()),
                &return_to_hand(target()),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(0, "Raise")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
