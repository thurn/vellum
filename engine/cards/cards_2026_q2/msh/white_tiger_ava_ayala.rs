// Generated from the card store by `just card header`: notes go below the end marker.
//! White Tiger, Ava Ayala {1}{G}
//! Legendary Creature — Human Hero, 2/2
//!
//! Power-up — {5}{G}: Put a +1/+1 counter on White Tiger and create The Tiger God, a legendary 4/4
//! green Cat God creature token with "The Tiger God can't be blocked by more than one creature."
//! (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this
//! turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: White Tiger, Ava Ayala
static THE_TIGER_GOD: CardDef = Token::TheTigerGod
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

pub static CARD: CardDef = Printed::WhiteTigerAvaAyala
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &THE_TIGER_GOD, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&THE_TIGER_GOD]);
