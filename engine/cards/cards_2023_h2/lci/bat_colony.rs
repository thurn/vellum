// Generated from the card store by `just card header`: notes go below the end marker.
//! Bat Colony {2}{W}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 black Bat creature token with flying for each mana
//! from a Cave spent to cast it.
//! Whenever a Cave you control enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

/// Each mana from a Cave spent to cast this.
const CAVE_MANA: Amount = Amount::Paid(PaidAmount::ManaSpentFrom {
    objects: Objects::This,
    from: Subtype::Cave,
});

const CAVE_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Cave), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::BatColony
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &BAT,
            CAVE_MANA,
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(CAVE_YOU_CONTROL),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&BAT]);
