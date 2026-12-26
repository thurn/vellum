//! A token copy of a creature that Metamorphic Alteration then makes a copy of another: it dies as
//! one object, with the copy effect that made it and not the Aura's (see [CR 111.3]): "The
//! characteristic values defined this way are functionally equivalent to the characteristic values
//! that are printed on a card".
//!
//! [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113

use crate::CARDS;
use crate::library::entry_choices::TOKEN_COPY_DIES;

#[test]
fn a_token_copy_leaves_an_auras_copy_effect_behind() {
    vellum_scenario::run(&CARDS, &TOKEN_COPY_DIES).unwrap_or_else(|e| panic!("{e}"));
}
