// Generated from the card store by `just card header`: notes go below the end marker.
//! Crop Sigil {G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may mill a card.
//! Delirium — {2}{G}, Sacrifice this enchantment: Return up to one target creature card and up to
//! one target land card from your graveyard to your hand. Activate only if there are four or more
//! card types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread d00e4cb167c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CropSigil
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &mill(you(), 1))),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&return_to_hand(Objects::And(&target(), &nth_target(1)))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
