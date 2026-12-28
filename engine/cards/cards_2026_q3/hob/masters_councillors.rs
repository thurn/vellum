// Generated from the card store by `just card header`: notes go below the end marker.
//! Master's Councillors {1}{U}
//! Creature — Human Advisor, 1/3
//!
//! Vigilance
//! This creature gets +2/+0 for each graveyard with seven or more cards in it.
//! Whenever you draw your second card each turn, target player mills three cards. (They put the top
//! three cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MastersCouncillors
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::PlayersWho(
                        Players::EachPlayer,
                        &Condition::Compare(
                            Amount::Count(&graveyard_of(&Players::You)),
                            Comparison::AtLeast,
                            Amount::Fixed(7),
                        ),
                    ),
                ),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
