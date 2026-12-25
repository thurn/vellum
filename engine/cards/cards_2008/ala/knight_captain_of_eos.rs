// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight-Captain of Eos {4}{W}
//! Creature — Human Knight, 2/2
//!
//! When this creature enters, create two 1/1 white Soldier creature tokens.
//! {W}, Sacrifice a Soldier: Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (unread f745fac9e819, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Knight-Captain of Eos
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::KnightCaptainOfEos
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 2)),
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Soldier))],
        ))
        .effect(&prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
