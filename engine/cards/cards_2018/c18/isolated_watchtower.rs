// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolated Watchtower
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Scry 1, then you may reveal the top card of your library. If a basic land card is
//! revealed this way, put it onto the battlefield tapped. Activate only if an opponent controls at
//! least two more lands than you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::IsolatedWatchtower
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Most(Players::EachOpponent, &LANDS),
                Comparison::AtLeast,
                Amount::Plus(2, &LANDS),
            ))
            .effect(&sequence(&[
                scry(you(), 1),
                may(you(), &reveal(top_of_library(&you(), 1))),
                if_then(
                    Condition::Is(those(), BASIC_LAND),
                    &put_onto_battlefield(&PutOnto {
                        tapped: true,
                        under: Some(Players::You),
                        ..onto_battlefield(those())
                    }),
                ),
            ])),
    ])
    .card();
