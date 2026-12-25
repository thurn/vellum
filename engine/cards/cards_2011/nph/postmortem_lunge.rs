// Generated from the card store by `just card header`: notes go below the end marker.
//! Postmortem Lunge {X}{B/P}
//! Sorcery
//!
//! ({B/P} can be paid with either {B} or 2 life.)
//! Return target creature card with mana value X from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread e263aa470f83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PostmortemLunge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
