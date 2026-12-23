// Generated from the card store by `just card header`: notes go below the end marker.
//! Canonized in Blood {1}{B}
//! Enchantment
//!
//! At the beginning of your end step, if you descended this turn, put a +1/+1 counter on target
//! creature you control. (You descended if a permanent card was put into your graveyard from
//! anywhere.)
//! {5}{B}{B}, Sacrifice this enchantment: Create a 4/3 white and black Vampire Demon creature token
//! with flying.
// End of the generated card header.
// Phase draft e1105474d488: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Canonized in Blood
static VAMPIRE_DEMON: CardDef = Token::VampireDemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CanonizedInBlood
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{5}{B}{B}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &VAMPIRE_DEMON, 1)),
    ])
    .card()
    .creating(&[&VAMPIRE_DEMON]);
