// Generated from the card store by `just card header`: notes go below the end marker.
//! Halana, Kessig Ranger {3}{G}
//! Legendary Creature — Human Archer Ranger, 3/4
//!
//! Reach
//! Whenever another creature you control enters, you may pay {2}. When you do, that creature deals
//! damage equal to its power to target creature.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HalanaKessigRanger
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive_carrying_objects(Condition::Did, 1, &Objects::TriggeredOn),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&damage_from(
                Objects::Carried,
                &Recipients::Permanents(target()),
                Amount::Power(Objects::Carried),
            )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
