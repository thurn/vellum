// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Patriarch {3}{B}{B}{B}
//! Legendary Creature — Human Wizard, 5/5
//!
//! {2}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
//! {2}{B}, Exile a creature card from your graveyard: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft a7ae2df043b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalPatriarch
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
