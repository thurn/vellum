// Generated from the card store by `just card header`: notes go below the end marker.
//! Said {2}{U}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard to your hand.
//!
//! Done {3}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.
// Provisional (unread 32a3a4455f5e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SaidDone,
    PrintedShape::Said,
    &[
        Printed::Said.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::Done.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ]))]),
    ],
);
