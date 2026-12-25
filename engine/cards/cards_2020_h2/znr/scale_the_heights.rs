// Generated from the card store by `just card header`: notes go below the end marker.
//! Scale the Heights {2}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on up to one target creature. You gain 2 life. You may play an additional
//! land this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread c5a708cb99b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaleTheHeights
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            gain_life(you(), 2),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();
