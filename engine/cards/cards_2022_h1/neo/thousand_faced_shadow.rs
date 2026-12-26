// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand-Faced Shadow {U}
//! Creature — Human Ninja, 1/1
//!
//! Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card
//! onto the battlefield from your hand tapped and attacking.)
//! Flying
//! When this creature enters from your hand, if it's attacking, create a token that's a copy of
//! another target attacking creature. The token enters tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThousandFacedShadow
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}{U}")),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::EntersFrom(Zone::Hand),
                    vellum_card::Subject::This,
                )
            },
        )
        .only_if(&Condition::Is(this(), Filter::Attacking))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&create_copies_arriving(
            you(),
            target(),
            Amount::Fixed(1),
            None,
            &Arrival::attacking(each_opponent()),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Token)),
    ])])
    .card();
