// Generated from the card store by `just card header`: notes go below the end marker.
//! Life {G}
//! Sorcery
//!
//! All lands you control become 1/1 creatures until end of turn. They're still lands.
//!
//! Death {1}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. You lose life equal to its
//! mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LifeDeath,
    PrintedShape::Life,
    &[
        Printed::Life.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[land(), yours()])),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ))]),
        Printed::Death.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
            ]))]),
    ],
);
