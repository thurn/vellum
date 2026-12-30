// Generated from the card store by `just card header`: notes go below the end marker.
//! Their Number Is Legion {X}{B}{B}{B}{B}
//! Sorcery
//!
//! Create X tapped 2/2 black Necron Warrior artifact creature tokens, then you gain life equal to
//! the number of artifacts you control. Exile Their Number Is Legion.
//! You may cast this card from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Their Number Is Legion
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef = Printed::TheirNumberIsLegion
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens_arriving(you(), &NECRON_WARRIOR, Amount::X, Arrival::TAPPED),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            },
            exile(this()),
        ])),
        Ability::cast_self_from(Zone::Graveyard),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card()
    .creating(&[&NECRON_WARRIOR]);
