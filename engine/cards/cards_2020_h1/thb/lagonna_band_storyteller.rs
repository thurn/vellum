// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagonna-Band Storyteller {3}{W}
//! Creature — Centaur Advisor, 3/4
//!
//! When this creature enters, you may put target enchantment card from your graveyard on top of
//! your library. If you do, you gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread d9da9db6d8cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LagonnaBandStoryteller
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            may(you(), &put_into_library(target(), LibraryPosition::Top)),
            if_then(
                Condition::Did,
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
