// Generated from the card store by `just card header`: notes go below the end marker.
//! Tymaret Calls the Dead {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Mill three cards. Then you may exile a creature or enchantment card from your graveyard.
//! If you do, create a 2/2 black Zombie creature token.
//! III — You gain X life and scry X, where X is the number of Zombies you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tymaret Calls the Dead
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::TymaretCallsTheDead
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::ENCHANTMENT),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ]),
            if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
        ])),
        Ability::chapter(3).where_x().effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::Scry {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::StopThen, Join::Stop]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&ZOMBIE]);
