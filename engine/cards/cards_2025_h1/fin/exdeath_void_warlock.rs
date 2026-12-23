// Generated from the card store by `just card header`: notes go below the end marker.
//! Exdeath, Void Warlock {1}{B}{G}
//! Legendary Creature — Spirit Warlock, 3/3
//!
//! When Exdeath enters, you gain 3 life.
//! At the beginning of your end step, if there are six or more permanent cards in your graveyard,
//! transform Exdeath.
//!
//! Neo Exdeath, Dimension's End
//! Legendary Creature — Spirit Avatar, */3
//!
//! Trample
//! Neo Exdeath's power is equal to the number of permanent cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ExdeathVoidWarlock,
    PrintedShape::ExdeathVoidWarlock,
    &[
        Printed::ExdeathVoidWarlock.abilities(&[
            when_enters(&gain_life(you(), 3)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::PERMANENT),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(6),
                ))
                .effect(&transform(this())),
        ]),
        Printed::NeoExdeathDimensionsEnd
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[power_is(&Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )))],
            })]),
    ],
);
