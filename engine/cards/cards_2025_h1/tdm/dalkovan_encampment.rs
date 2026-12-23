// Generated from the card store by `just card header`: notes go below the end marker.
//! Dalkovan Encampment
//! Land
//!
//! This land enters tapped unless you control a Swamp or a Mountain.
//! {T}: Add {W}.
//! {2}{W}, {T}: Whenever you attack this turn, create two 1/1 red Warrior creature tokens that are
//! tapped and attacking. Sacrifice them at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::DalkovanEncampment
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Mountain),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP])).effect(&grant_trigger(3)),
        Ability::triggered(&Trigger::attack(Players::You).until(Duration::EndOfTurn)).effect(
            &sequence(&[
                create_attacking_tokens(Players::You, &WARRIOR, 2, Players::EachOpponent),
                delay_with(4, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&WARRIOR]);
