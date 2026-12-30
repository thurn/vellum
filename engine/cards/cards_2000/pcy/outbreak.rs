// Generated from the card store by `just card header`: notes go below the end marker.
//! Outbreak {3}{B}
//! Sorcery
//!
//! You may discard a Swamp card rather than pay this spell's mana cost.
//! Choose a creature type. All creatures of that type get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outbreak
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::discard(Filter::Subtype(Subtype::Swamp))],
    )])
    .card();
