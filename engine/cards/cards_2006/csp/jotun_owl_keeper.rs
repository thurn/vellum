// Generated from the card store by `just card header`: notes go below the end marker.
//! Jötun Owl Keeper {2}{W}
//! Creature — Giant, 3/3
//!
//! Cumulative upkeep {W} or {U} (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this creature dies, create a 1/1 white Bird creature token with flying for each age counter
//! on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jötun Owl Keeper
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::JotunOwlKeeper
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{W/U}"))),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &BIRD,
            Amount::Counters(Objects::This, CounterKind::Age),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BIRD]);
