// Generated from the card store by `just card header`: notes go below the end marker.
//! Elenda, Saint of Dusk {2}{W}{B}
//! Legendary Creature — Vampire Knight, 4/4
//!
//! Lifelink, hexproof from instants
//! As long as your life total is greater than your starting life total, Elenda gets +1/+1 and has
//! menace. Elenda gets an additional +5/+5 as long as your life total is at least 10 greater than
//! your starting life total.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const START: Amount = Amount::StartingLife(Players::You);

pub static CARD: CardDef = Printed::ElendaSaintOfDusk
    .keywords(Keywords::LIFELINK.union(Keywords::HEXPROOF_FROM_INSTANTS))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::MoreThan,
                START,
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Plus(10, &START),
            )),
            modifications: &[Modification::ModifyPt(5, 5)],
        })
        .in_paragraph_before(),
    ])
    .card();
