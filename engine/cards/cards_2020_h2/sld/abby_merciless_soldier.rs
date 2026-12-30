// Generated from the card store by `just card header`: notes go below the end marker.
//! Abby, Merciless Soldier {1}{R}{G}
//! Legendary Creature — Human Survivor, 4/4
//!
//! When you cast this spell, create a number of 1/1 black Fungus Zombie creature tokens named
//! Cordyceps Infected equal to the amount of mana spent to cast it.
//! Abby enters under the control of an opponent of your choice.
//! Partner—Survivors (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Abby, Merciless Soldier
static CORDYCEPS_INFECTED: CardDef = Token::CordycepsInfected.card();

pub static CARD: CardDef = Printed::AbbyMercilessSoldier
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&create_tokens_arriving(
                you(),
                &CORDYCEPS_INFECTED,
                Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
                Arrival::NONE,
            )),
        Ability::replacing(&Replacement::ENTERS_UNDER_CHOSEN_OPPONENT),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&CORDYCEPS_INFECTED]);
