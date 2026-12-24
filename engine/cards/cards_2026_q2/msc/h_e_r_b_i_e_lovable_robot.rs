// Generated from the card store by `just card header`: notes go below the end marker.
//! H.E.R.B.I.E., Lovable Robot {2}
//! Legendary Artifact Creature — Robot Scout, 1/1
//!
//! Flying
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, surveil
//! 1.
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 461a838fc40a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HERBIELovableRobot
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&surveil(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
