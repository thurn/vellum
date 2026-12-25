// Generated from the card store by `just card header`: notes go below the end marker.
//! Anticausal Vestige {6}
//! Creature — Eldrazi, 7/5
//!
//! When this creature leaves the battlefield, draw a card, then you may put a permanent card with
//! mana value less than or equal to the number of lands you control from your hand onto the
//! battlefield tapped.
//! Warp {4} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

/// "A permanent card with mana value less than or equal to the number of lands you control".
const CHEAP_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Count(&LANDS)),
    ),
]);

pub static CARD: CardDef = Printed::AnticausalVestige
    .abilities(&[when_leaves(&sequence(&[
        draw(you(), 1),
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), CHEAP_PERMANENT),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .casting(&[CastingOption::warp(mana("{4}"))])
    .card();
