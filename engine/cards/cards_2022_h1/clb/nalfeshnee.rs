// Generated from the card store by `just card header`: notes go below the end marker.
//! Nalfeshnee {5}{R}
//! Creature — Beast Demon, 4/6
//!
//! Flying
//! Whenever you cast a spell from exile, copy it. You may choose new targets for the copy. If it's
//! a permanent spell, the copy gains haste and "At the beginning of the end step, sacrifice this
//! permanent." (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it's a permanent spell, the copy gains ..." is an instruction that follows the copying, not
/// an exception of the copy, so a later copy of the token has neither ability. The token keeps what
/// its spell gained on the stack.
pub static CARD: CardDef = Printed::Nalfeshnee
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(Players::You, Filter::Any, Zone::Exile)).effect(
            &sequence(&[
                copy_spell(Objects::TriggeredOn),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                    &modify(
                        those(),
                        &[
                            Modification::AddKeywords(Keywords::HASTE),
                            Modification::Grant(GrantIx::new(0)),
                        ],
                        Duration::Indefinite,
                    ),
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
