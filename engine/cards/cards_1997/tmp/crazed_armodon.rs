// Generated from the card store by `just card header`: notes go below the end marker.
//! Crazed Armodon {2}{G}{G}
//! Creature — Elephant, 3/3
//!
//! {G}: This creature gets +3/+0 and gains trample until end of turn. Destroy this creature at the
//! beginning of the next end step. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 71960deca718, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrazedArmodon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .once_each_turn()
            .effect(&sequence(&[
                modify(
                    this(),
                    &[
                        Modification::ModifyPt(3, 0),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
