// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph of New Capenna {2}{W}
//! Creature — Angel Soldier, 2/2
//!
//! Flying
//! {4}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either
//! {B} or 2 life.)
//!
//! Seraph of New Phyrexia
//! Creature — Phyrexian Angel, 3/3
//!
//! Flying
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this
//! creature gets +2/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SeraphOfNewCapenna,
    PrintedShape::SeraphOfNewCapenna,
    &[
        Printed::SeraphOfNewCapenna
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::mana(mana("{B/P}{4}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::SeraphOfNewPhyrexia
            .keywords(Keywords::FLYING)
            .abilities(&[whenever_attacks(&sequence(&[
                may(
                    you(),
                    &sacrifice_another(
                        you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::ARTIFACT),
                        ]),
                    ),
                ),
                if_then(
                    Condition::Did,
                    &modify(this(), &[Modification::ModifyPt(2, 1)], Duration::EndOfTurn),
                ),
            ]))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
