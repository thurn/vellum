// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppression Ray {3}{W/U}{W/U}
//! Sorcery
//!
//! Tap all creatures target player controls. You may pay any amount of {E}. If you do, choose up to
//! that many creatures tapped this way. Put a stun counter on each of them. (If a permanent with a
//! stun counter would become untapped, remove one from it instead.)
//!
//! Orderly Plaza
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SuppressionRay,
    PrintedShape::SuppressionRay,
    &[
        Printed::SuppressionRay.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Tap(cards_in(Zone::Battlefield, &target_player(), creature())),
                may_pay_any_counters(you(), CounterKind::Energy),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        Effect::ChooseCards {
                            player: you(),
                            among: Objects::Matching(&Objects::Tapped, creature()),
                            count: Amount::Paid(PaidAmount::CountersPaid),
                            limit: PickLimit::UpTo,
                            prompt: Prompt::new(Purpose::Choose),
                        },
                        add_counters(those(), CounterKind::Stun, 1),
                    ]),
                ),
            ]))]),
        Printed::OrderlyPlaza.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b00_0011,
                amount: 1,
            }),
        ]),
    ],
);
