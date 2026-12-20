// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephalia Moondrakes {5}{U}{U}
//! Creature — Drake, 5/5
//!
//! Flying
//! When this creature enters, target creature gains flying until end of turn.
//! {4}{U}{U}, Exile this card from your graveyard: Creatures you control gain flying until end of
//! turn.
// End of the generated card header.
// Phase draft c274e3f28ba6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NephaliaMoondrakes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{4}{U}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
