// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Filth {B}{G}
//! Sorcery
//!
//! Choose target creature. Mill four cards, then that creature gets -1/-1 until end of turn for
//! each land card in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInFilth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            mill(you(), 4),
            modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::LAND),
                    )),
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::LAND),
                    )),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
