// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth Resplendent {3}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 5
//!
//! +1: Choose up to one target creature. Put a +1/+1 counter and a counter from among flying, first
//! strike, lifelink, or vigilance on it.
//! −3: Look at the top seven cards of your library. You may put a permanent card with mana value 3
//! or less from among them onto the battlefield with a shield counter on it. Put the rest on the
//! bottom of your library in a random order.
//! −7: Create five 3/3 white Angel creature tokens with flying.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elspeth Resplendent
/// The keyword counter is chosen first, and then it and the +1/+1 counter are put on at the same
/// time (see the ruling), so each choice is one instruction.
static BOTH_COUNTERS: [Effect; 4] = [
    add_counter_kinds(
        target(),
        &[(CounterKind::PlusOne, 1), (CounterKind::Flying, 1)],
    ),
    add_counter_kinds(
        target(),
        &[(CounterKind::PlusOne, 1), (CounterKind::FirstStrike, 1)],
    ),
    add_counter_kinds(
        target(),
        &[(CounterKind::PlusOne, 1), (CounterKind::Lifelink, 1)],
    ),
    add_counter_kinds(
        target(),
        &[(CounterKind::PlusOne, 1), (CounterKind::Vigilance, 1)],
    ),
];
static SHIELDED: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]),
    to: PutTo::BattlefieldWithCounter(CounterKind::Shield),
    different: None,
};
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ElspethResplendent
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&one_of(&BOTH_COUNTERS)),
        Ability::activated(Cost::loyalty(-3)).effect(&dig_choose(
            you(),
            7,
            &SHIELDED,
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::activated(Cost::loyalty(-7)).effect(&create_tokens(you(), &ANGEL, 5)),
    ])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
