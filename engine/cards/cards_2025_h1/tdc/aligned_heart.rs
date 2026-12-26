// Generated from the card store by `just card header`: notes go below the end marker.
//! Aligned Heart {2}{W}
//! Enchantment
//!
//! Flurry — Whenever you cast your second spell each turn, put a rally counter on this enchantment.
//! Then create a 1/1 white Monk creature token with prowess for each rally counter on it. (Whenever
//! you cast a noncreature spell, the token gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread c1659ad77fc9, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aligned Heart
static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::AlignedHeart
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::Rally, 1),
        create_tokens_arriving(
            you(),
            &MONK,
            Amount::Counters(Objects::This, CounterKind::Rally),
            Arrival::NONE,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card()
    .creating(&[&MONK]);
