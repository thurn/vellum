// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Nazgûl {3}{U}{B}
//! Legendary Creature — Wraith Noble, 4/3
//!
//! Flying
//! Wraiths you control have protection from Ring-bearers.
//! Whenever you cast an instant or sorcery spell, create a 3/3 black Wraith creature token with
//! menace. Then if you control nine or more Wraiths, Wraiths you control have base power and
//! toughness 9/9 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WRAITH: CardDef = Token::WraithToken.keywords(Keywords::MENACE).card();
const WRAITHS: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Wraith), yours()]));
const RING_BEARERS: Filter = Filter::RingBearer(&Players::EachPlayer);

pub static CARD: CardDef = Printed::LordOfTheNazgul
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: WRAITHS,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(&RING_BEARERS))],
        }),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                create_tokens(you(), &WRAITH, 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&WRAITHS),
                        Comparison::AtLeast,
                        Amount::Fixed(9),
                    ),
                    &modify(
                        WRAITHS,
                        &[Modification::SetBasePt(
                            &Amount::Fixed(9),
                            &Amount::Fixed(9),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&WRAITH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
