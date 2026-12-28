// Generated from the card store by `just card header`: notes go below the end marker.
//! The Destruction of Praxis {3}{B}{B}
//! Sorcery
//!
//! Strange new worlds — All creatures get -X/-X until end of turn, where X is the number of
//! differently named lands you control. If X is 6 or more, create two 2/1 red Klingon Warrior
//! creature tokens with haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Destruction of Praxis
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::TheDestructionOfPraxis
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(
                &Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            )],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(6)),
            &create_tokens(you(), &KLINGON_WARRIOR, 2),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
