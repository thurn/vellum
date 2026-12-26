// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloakwood Hermit {2}{G}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "At the beginning of your end step, if a creature card was put
//! into your graveyard from anywhere this turn, create two tapped 1/1 green Squirrel creature
//! tokens."
// End of the generated card header.
// Provisional (unread ecb6416cf00b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cloakwood Hermit
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::CloakwoodHermit
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Token),
                        ]),
                        None,
                    )),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tapped_tokens(you(), &SQUIRREL, 2)),
    ])
    .card()
    .creating(&[&SQUIRREL]);
