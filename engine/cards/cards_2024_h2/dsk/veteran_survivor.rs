// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Survivor {W}
//! Creature — Human Survivor, 2/1
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, exile up to
//! one target card from a graveyard.
//! As long as there are three or more cards exiled with this creature, it gets +3/+3 and has
//! hexproof. (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranSurvivor
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile_linked(target())),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::ExiledWithThis),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
