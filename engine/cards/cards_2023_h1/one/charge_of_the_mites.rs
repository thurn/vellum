// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge of the Mites {2}{W}
//! Instant
//!
//! Choose one —
//! • Charge of the Mites deals damage equal to the number of creatures you control to target
//! creature or planeswalker.
//! • Create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token
//! can't block." (Players dealt combat damage by them also get a poison counter.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Charge of the Mites
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::ChargeOfTheMites
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(creature_you_control())),
            },
            &[TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]))],
        ),
        Mode::new(&create_tokens(you(), &PHYREXIAN_MITE, 2), &[]),
    ]))])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
