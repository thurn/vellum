// Generated from the card store by `just card header`: notes go below the end marker.
//! Call Forth the Tempest {5}{R}{R}{R}
//! Sorcery
//!
//! Cascade, cascade (When you cast this spell, exile cards from the top of your library until you
//! exile a nonland card that costs less. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom of your library in a random order. Then do it again.)
//! Call Forth the Tempest deals damage to each creature your opponents control equal to the total
//! mana value of other spells you've cast this turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallForthTheTempest
    .abilities(&[
        Ability::cascade(),
        Ability::cascade(),
        Ability::spell()
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::OTHER_SPELLS_CAST_MANA_VALUE,
            }),
    ])
    .card();
