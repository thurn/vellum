// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastline Marauders {2}{R}
//! Creature — Human Pirate, 0/3
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each land defending player
//! controls.
//! Encore {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread d0b02b651a0a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastlineMarauders
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::encore(
            mana("{4}{R}{R}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
