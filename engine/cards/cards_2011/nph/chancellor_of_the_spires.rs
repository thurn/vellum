// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of the Spires {4}{U}{U}{U}
//! Creature — Phyrexian Sphinx, 5/7
//!
//! You may reveal this card from your opening hand. If you do, at the beginning of the first
//! upkeep, each opponent mills seven cards.
//! Flying
//! When this creature enters, you may cast target instant or sorcery card from an opponent's
//! graveyard without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::ChancellorOfTheSpires
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_UPKEEP).effect(&mill(Players::EachOpponent, 7)),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                    Filter::Owned(&Players::EachOpponent),
                ]),
            ))
            .effect(&may_cast_on(you(), target(), &CastTerms::FREE)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
