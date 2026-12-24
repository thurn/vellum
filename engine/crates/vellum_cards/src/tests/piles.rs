//! A pile that neither oracle puts away whole, played as a scenario here instead of in a card's
//! file. `card diverge` records an oracle that is wrong only when the other oracle passes, and
//! here both fail.
//!
//! Genesis Wave says: "Then put all cards revealed this way that weren't put onto the battlefield
//! into your graveyard." An Aura chosen with nothing to enchant remains in the library
//! ([CR 303.4g]), so it is one of those cards. `XMage` and Forge both leave it on top of the
//! library.
//!
//! [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g

use crate::CARDS;

#[test]
fn an_aura_that_could_not_enter_goes_to_the_graveyard_with_the_rest() {
    vellum_scenario::run(&CARDS, &crate::library::piles::WAVE_AURA)
        .unwrap_or_else(|e| panic!("{e}"));
}
