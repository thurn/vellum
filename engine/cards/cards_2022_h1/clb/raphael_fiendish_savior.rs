// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, Fiendish Savior {3}{B}{R}
//! Legendary Creature — Devil Noble, 4/4
//!
//! Flying
//! Other Demons, Devils, Imps, and Tieflings you control get +1/+1 and have lifelink.
//! At the beginning of each end step, if a creature card was put into your graveyard from anywhere
//! this turn, create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage
//! to any target."
// End of the generated card header.
// Provisional (unread 975121213eed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Raphael, Fiendish Savior
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::RaphaelFiendishSavior
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Demon),
                    Filter::Subtype(Subtype::Devil),
                    Filter::Subtype(Subtype::Imp),
                    Filter::Subtype(Subtype::Tiefling),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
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
            .effect(&create_tokens(you(), &DEVIL, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&DEVIL]);
