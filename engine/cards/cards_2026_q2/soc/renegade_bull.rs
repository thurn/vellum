// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Bull {4}{R}
//! Creature — Ox, 0/5
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where
//! X is that spell's mana value.
//! Whenever this creature attacks, exile up to one target instant or sorcery card from your
//! graveyard and copy it. You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RenegadeBull
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        whenever_attacks(&sequence(&[
            exile(target()),
            may_cast_copy_free(Players::You, those()),
        ]))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
