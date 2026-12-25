// Generated from the card store by `just card header`: notes go below the end marker.
//! Pippin, Guard of the Citadel {W}{U}
//! Legendary Creature — Halfling Soldier, 2/2
//!
//! Vigilance, ward {1}
//! {T}: Another target creature you control gains protection from the card type of your choice
//! until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by
//! anything of that type.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_CARD_TYPE: Filter = Filter::Chosen(ChosenKind::CardType);

pub static CARD: CardDef = Printed::PippinGuardOfTheCitadel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::From(
                    &CHOSEN_CARD_TYPE,
                ))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
