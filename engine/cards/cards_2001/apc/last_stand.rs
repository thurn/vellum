// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Stand {W}{U}{B}{R}{G}
//! Sorcery
//!
//! Target opponent loses 2 life for each Swamp you control. Last Stand deals damage to target
//! creature equal to the number of Mountains you control. Create a 1/1 green Saproling creature
//! token for each Forest you control. You gain 2 life for each Plains you control. Draw a card for
//! each Island you control, then discard that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::LastStand
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::opponent(), TargetSpec::creature()])
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        yours(),
                    ]))),
                ),
            },
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    yours(),
                ]))),
            },
            create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    yours(),
                ]))),
                Arrival::NONE,
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        yours(),
                    ]))),
                ),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    yours(),
                ]))),
            },
            Effect::Discard {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))])
    .card()
    .creating(&[&SAPROLING]);
