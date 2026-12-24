// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom Connoisseur {1}{G}
//! Creature — Human Druid, 2/2
//!
//! Alliance — Whenever another creature you control enters, this creature gains deathtouch until
//! end of turn. If this is the second time this ability has resolved this turn, all creatures you
//! control gain deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::VenomConnoisseur
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(creature_you_control()),
    ))
    .effect(&sequence(&[
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
