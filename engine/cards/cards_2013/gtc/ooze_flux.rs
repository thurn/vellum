// Generated from the card store by `just card header`: notes go below the end marker.
//! Ooze Flux {3}{G}
//! Enchantment
//!
//! {1}{G}, Remove one or more +1/+1 counters from among creatures you control: Create an X/X green
//! Ooze creature token, where X is the number of +1/+1 counters removed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::CountersPaid),
};

pub static CARD: CardDef = Printed::OozeFlux
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::remove_counters_among_x(
            CounterKind::PlusOne,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .x_not_zero()
    .where_x()
    .effect(&Effect::CreateSizedTokens(&SIZED_OOZE))])
    .card()
    .creating(&[&OOZE]);
