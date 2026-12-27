// Generated from the card store by `just card header`: notes go below the end marker.
//! Havengul Runebinder {2}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! {2}{U}, {T}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature
//! token, then put a +1/+1 counter on each Zombie creature you control.
// End of the generated card header.
// Provisional (unread 89dd53baf2f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Havengul Runebinder
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::HavengulRunebinder
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&sequence(&[
        create_tokens(you(), &ZOMBIE, 1),
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ZOMBIE]);
