// Generated from the card store by `just card header`: notes go below the end marker.
//! Back for Seconds {2}{B}
//! Sorcery
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Return up to two target creature cards from your graveyard to your hand. If this spell was
//! bargained, you may put one of those cards with mana value 4 or less onto the battlefield instead
//! of putting it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TARGETS: Objects = target();

pub static CARD: CardDef = Printed::BackForSeconds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&sequence(&[
            if_then(
                Condition::Paid(CastingKind::Bargain),
                &sequence(&[
                    may_choose(
                        you(),
                        Objects::Matching(&TARGETS, mana_value_at_most(4)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    put_onto_battlefield(&PutOnto {
                        objects: those(),
                        under: None,
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ]),
            ),
            return_to_hand(Objects::Matching(&TARGETS, Filter::InZone(Zone::Graveyard))),
        ]))])
    .casting(&[CastingOption::Bargain])
    .card();
