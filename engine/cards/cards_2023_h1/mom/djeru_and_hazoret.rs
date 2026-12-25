// Generated from the card store by `just card header`: notes go below the end marker.
//! Djeru and Hazoret {2}{R}{R}{W}
//! Legendary Creature — Human God, 5/4
//!
//! As long as you have one or fewer cards in hand, Djeru and Hazoret has vigilance and haste.
//! Whenever Djeru and Hazoret attacks, look at the top six cards of your library. You may exile a
//! legendary creature card from among them. Put the rest on the bottom of your library in a random
//! order. Until end of turn, you may cast the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_LEGEND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ]),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::DjeruAndHazoret
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtMost,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::HASTE),
            )],
        }),
        whenever_attacks(&sequence(&[
            dig(
                you(),
                6,
                Taken::Choose(&EXILE_A_LEGEND),
                LibraryOrder::Random,
            ),
            permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::FREE),
        ])),
    ])
    .card();
