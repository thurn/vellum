// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Intervention {X}{U}{U}
//! Instant
//!
//! Choose one —
//! • Look at the top X cards of your library. Put up to two of them into your hand and the rest on
//! the bottom of your library in a random order.
//! • Counter target spell unless its controller pays twice {X}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassasIntervention
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Dig {
                player: you(),
                library: None,
                look: Amount::X,
                take: Taken::Choose(&Choose {
                    count: 2,
                    up_to: true,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Random),
            },
            &[],
        ),
        Mode::new(
            &unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Times(2, &Amount::X))),
            ),
            &[TargetSpec::spell()],
        ),
    ]))])
    .card();
