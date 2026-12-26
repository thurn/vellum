// Generated from the card store by `just card header`: notes go below the end marker.
//! Finale of Promise {X}{R}{R}
//! Sorcery
//!
//! You may cast up to one target instant card and/or up to one target sorcery card from your
//! graveyard each with mana value X or less without paying their mana costs. If a spell cast this
//! way would be put into your graveyard, exile it instead. If X is 10 or more, copy each of those
//! spells twice. You may choose new targets for the copies.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms = CastTerms::FREE.exiled_instead();

pub static CARD: CardDef = Printed::FinaleOfPromise
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most_x(),
                ]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::You),
                    mana_value_at_most_x(),
                ]),
            ),
        ])
        .effect(&sequence(&[
            may_cast_up_to_on(you(), Objects::And(&target(), &nth_target(1)), &TERMS, 2),
            if_then(
                Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
                &copy_spell_times(those(), Amount::Fixed(2)),
            ),
        ]))])
    .card();
