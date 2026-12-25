// Generated from the card store by `just card header`: notes go below the end marker.
//! Kangee's Lieutenant {2}{W}
//! Creature — Bird Soldier, 1/1
//!
//! Flying
//! Whenever this creature attacks, attacking creatures with flying get +1/+1 until end of turn.
//! Encore {5}{W} ({5}{W}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 6827ee145996, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KangeesLieutenant
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::encore(
            mana("{5}{W}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
