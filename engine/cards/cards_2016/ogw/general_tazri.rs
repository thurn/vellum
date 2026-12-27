// Generated from the card store by `just card header`: notes go below the end marker.
//! General Tazri {4}{W}
//! Legendary Creature — Human Ally, 3/4
//!
//! When General Tazri enters, you may search your library for an Ally creature card, reveal it, put
//! it into your hand, then shuffle.
//! {W}{U}{B}{R}{G}: Ally creatures you control get +X/+X until end of turn, where X is the number
//! of colors among those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALLIES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Ally),
    Filter::Whose(&Players::You),
]));
static ALLY_COLORS: Amount = Amount::Distinct(Quality::Color, &ALLIES_YOU_CONTROL);

pub static CARD: CardDef = Printed::GeneralTazri
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Ally),
                ]),
                Found::RevealToHand,
            ),
        )),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}"))).effect(&modify(
            ALLIES_YOU_CONTROL,
            &[Modification::plus_pt_by(&ALLY_COLORS, &ALLY_COLORS)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
