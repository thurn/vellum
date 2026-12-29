// Generated from the card store by `just card header`: notes go below the end marker.
//! Charred Graverobber {2}{B}
//! Creature — Skeleton Mercenary, 3/1
//!
//! When this creature enters, return target outlaw card from your graveyard to your hand.
//! Escape—{3}{B}{B}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharredGraverobber
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Assassin),
                        Filter::Subtype(Subtype::Mercenary),
                        Filter::Subtype(Subtype::Pirate),
                        Filter::Subtype(Subtype::Rogue),
                        Filter::Subtype(Subtype::Warlock),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{B}{B}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card();
