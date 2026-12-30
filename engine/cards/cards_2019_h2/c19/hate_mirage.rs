// Generated from the card store by `just card header`: notes go below the end marker.
//! Hate Mirage {3}{R}
//! Sorcery
//!
//! Choose up to two target creatures you don't control. For each of those creatures, create a token
//! that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HateMirage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&sequence(&[
                for_each_object(target(), &create_copy(you(), Objects::Each)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();
