// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant Raiders {3}{U}
//! Creature — Human Pirate, 2/4
//!
//! Whenever this creature or another Pirate you control enters, tap up to one target creature. That
//! creature doesn't untap during its controller's untap step for as long as you control this
//! creature.
// End of the generated card header.
// Provisional (unread ecc0b90ad937, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MerchantRaiders
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(target()),
                    when: When::Never,
                },
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ]))])
    .card();
