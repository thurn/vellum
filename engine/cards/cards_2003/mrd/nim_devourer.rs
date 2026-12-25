// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Devourer {3}{B}{B}
//! Creature — Zombie, 4/1
//!
//! This creature gets +1/+0 for each artifact you control.
//! {B}{B}: Return this card from your graveyard to the battlefield, then sacrifice a creature.
//! Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread daf5f10b6c17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimDevourer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{B}{B}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&sequence(&[
                return_to_battlefield(this()),
                sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
