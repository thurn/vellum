// Generated from the card store by `just card header`: notes go below the end marker.
//! Rags {2}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
//!
//! Riches {5}{U}{U}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Each opponent chooses a creature they control. You gain control of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RagsRiches,
    PrintedShape::Rags,
    &[
        Printed::Rags.abilities(&[Ability::spell().effect(&modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))]),
        Printed::Riches
            .abilities(&[Ability::spell().effect(&sequence(&[
                for_each_player(
                    each_opponent(),
                    &choose(
                        that_player(),
                        permanents_controlled_by(&Players::ThatPlayer, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                ),
                modify(those(), &[Modification::Control], Duration::Indefinite),
            ]))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
