// Generated from the card store by `just card header`: notes go below the end marker.
//! Safe Haven
//! Land
//!
//! {2}, {T}: Exile target creature you control.
//! At the beginning of your upkeep, you may sacrifice this land. If you do, return each card exiled
//! with this land to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafeHaven
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &return_to_battlefield(exiled_with_this())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
