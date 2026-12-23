// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Request {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. You may attach an Equipment you control to that creature. If you do, unattach it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]));

pub static CARD: CardDef = Printed::UnexpectedRequest
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                may_choose(
                    you(),
                    EQUIPMENT_YOU_CONTROL,
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                attach(those(), target()),
                if_then(if_you_do(), &delay_with(1, those())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&Effect::Unattach(carried_object())),
    ])
    .card();
