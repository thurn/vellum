// Generated from the card store by `just card header`: notes go below the end marker.
//! Preston, the Vanisher {3}{W}
//! Legendary Creature — Rabbit Wizard, 2/5
//!
//! Whenever another nontoken creature you control enters, if it wasn't cast, create a token that's
//! a copy of that creature, except it's a 0/1 white Illusion.
//! {1}{W}, Sacrifice five Illusions: Exile target nonland permanent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{ColorWords, Subject};

const ANOTHER_NONTOKEN_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        nontoken(),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::PrestonTheVanisher
    .abilities(&[
        Ability::triggered(&ANOTHER_NONTOKEN_CREATURE_ENTERS)
            .only_if(&Condition::EnteredUncast)
            .effect(&create_copy_except(you(), that_card(), ExceptIx::new(0))),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Illusion), 5)],
        ))
        .target(&TargetSpec::permanent(nonland()))
        .effect(&exile(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(0, 1),
        CopyChange::Colors(ColorWords::new(Colors::WHITE)),
        CopyChange::CreatureType(Subtype::Illusion),
    ])])
    .card();
