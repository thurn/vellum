// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Reunion {X}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may choose a creature type and behold two
//! creatures of that type.
//! Search your library for a creature card with mana value X or less, reveal it, put it into your
//! hand, then shuffle. If this spell's additional cost was paid and the revealed card is the chosen
//! type, put that card onto the battlefield instead of putting it into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialReunion
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold_n_of_a_type(
            &Filter::Types(Types::CREATURE),
            2,
        )],
    }])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
        Found::EntersInsteadOfHandIf {
            condition: &Condition::Paid(CastingKind::Additional),
            filter: &Filter::Chosen(ChosenKind::CreatureType),
        },
    ))])
    .card();
