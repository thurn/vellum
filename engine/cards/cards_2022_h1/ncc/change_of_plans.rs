// Generated from the card store by `just card header`: notes go below the end marker.
//! Change of Plans {X}{1}{U}
//! Instant
//!
//! Each of X target creatures you control connive. You may have any number of them phase out. (To
//! have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put
//! a +1/+1 counter on that creature. Treat phased-out permanents and anything attached to them as
//! though they don't exist until their controller's next turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

static CONNIVE_THEN_PHASE: Effect = sequence(&[
    Effect::Keyword(&KeywordEffect::Connive {
        objects: target(),
        count: Amount::Fixed(1),
    }),
    choose_any_number(you(), target(), Prompt::new(Purpose::Choose)),
    phase_out(those()),
]);

pub static CARD: CardDef = Printed::ChangeOfPlans
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&CONNIVE_THEN_PHASE)])
    .card();
