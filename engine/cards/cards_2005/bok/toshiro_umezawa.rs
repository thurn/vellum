// Generated from the card store by `just card header`: notes go below the end marker.
//! Toshiro Umezawa {1}{B}{B}
//! Legendary Creature — Human Samurai, 2/2
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! Whenever a creature an opponent controls dies, you may cast target instant card from your
//! graveyard. If that spell would be put into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::ToshiroUmezawa
    .abilities(&[
        Ability::bushido(1),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.exiled_instead() },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::It),
    ])])
    .card();
