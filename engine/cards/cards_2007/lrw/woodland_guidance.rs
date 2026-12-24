// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Guidance {3}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand. Clash with an opponent. If you win, untap
//! all Forests you control. (Each clashing player reveals the top card of their library, then puts
//! that card on their choice of the top or bottom. A player wins if their card had a greater mana
//! value.)
//! Exile Woodland Guidance.
// End of the generated card header.
// Provisional (unread 907a65321481, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandGuidance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            sequence(&[
                return_to_hand(target()),
                clash_with_an_opponent(),
                if_then(
                    if_you_win_the_clash(),
                    &Effect::Untap(permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            ]),
            exile(this()),
        ]))])
    .card();
