// Generated from the card store by `just card header`: notes go below the end marker.
//! Roll-Roll-Roll-Roll {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III, IV — Exile up to one target creature or land you control. If you do, return it to
//! the battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 6314a0b30375, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollRollRollRoll
    .abilities(&[
        Ability::chapters::<1, 4>()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(Condition::Did, &delay_with(1, those())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
