// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisay, Weatherlight Captain {2}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Sisay gets +1/+1 for each color among other legendary permanents you control.
//! {W}{U}{B}{R}{G}: Search your library for a legendary permanent card with mana value less than
//! Sisay's power, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_LEGENDS: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
])));

static THEIR_COLORS: Amount = Amount::Distinct(Quality::Color, &OTHER_LEGENDS);

pub static CARD: CardDef = Printed::SisayWeatherlightCaptain
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&THEIR_COLORS, &THEIR_COLORS)],
        }),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::LessThan,
                    StatValue::SourcePower,
                ),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
            Found::ThatCardOntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
