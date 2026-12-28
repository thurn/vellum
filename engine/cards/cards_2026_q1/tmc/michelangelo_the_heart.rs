// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, the Heart {1}{G}
//! Legendary Creature — Mutant Ninja Turtle, 2/1
//!
//! Trample
//! Raid (the Fridge) — At the beginning of your second main phase, if you attacked this turn, put a
//! +1/+1 counter on target creature and create a Food token.
//! Partner—Character select (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::MichelangeloTheHeart
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) })
            .only_if(&Condition::AttackedThisTurn(Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                create_tokens(you(), &FOOD, 1),
            ])),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Raid (the Fridge)")])
    .card()
    .creating(&[&FOOD]);
