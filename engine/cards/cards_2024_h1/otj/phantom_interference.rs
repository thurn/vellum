// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Interference {U}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {3} — Create a 2/2 white Spirit creature token with flying.
//! + {1} — Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenW22.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PhantomInterference
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(&create_tokens(you(), &SPIRIT, 1), &[]).costed(mana("{3}"), None),
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
            &[TargetSpec::spell()],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
