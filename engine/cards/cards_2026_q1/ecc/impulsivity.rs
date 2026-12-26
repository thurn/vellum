// Generated from the card store by `just card header`: notes go below the end marker.
//! Impulsivity {6}{R}
//! Creature — Elemental Incarnation, 7/5
//!
//! When this creature enters, you may cast target instant or sorcery card from a graveyard without
//! paying its mana cost. If that spell would be put into a graveyard, exile it instead.
//! Encore {7}{R}{R} ({7}{R}{R}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 17d10c48573c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Impulsivity
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
        Ability::encore(
            mana("{7}{R}{R}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
        (3, Reference::It),
    ])])
    .card();
