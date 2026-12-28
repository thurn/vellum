// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Jane Foster {3}{W}
//! Legendary Creature — Human Doctor, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When Doctor Jane Foster enters, return target creature card with mana value 3 or less from your
//! graveyard to your hand. If you gained life this turn, return that card to the battlefield
//! instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoctorJaneFoster
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &return_to_battlefield(target()),
            &return_to_hand(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
