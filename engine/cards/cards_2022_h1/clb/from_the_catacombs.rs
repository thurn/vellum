// Generated from the card store by `just card header`: notes go below the end marker.
//! From the Catacombs {3}{B}{B}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control with a corpse
//! counter on it. You take the initiative. If that creature would leave the battlefield, exile it
//! instead of putting it anywhere else.
//! Escape—{3}{B}{B}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FromTheCatacombs
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    counters: &[(CounterKind::Corpse, Amount::Fixed(1))],
                    ..onto_battlefield_under(target(), you())
                }),
                exile_instead_if_it_leaves(those()),
                take_initiative(you()),
            ])),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{B}{B}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
