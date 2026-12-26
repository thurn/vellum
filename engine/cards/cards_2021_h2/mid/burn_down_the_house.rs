// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn Down the House {3}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Burn Down the House deals 5 damage to each creature and each planeswalker.
//! • Create three 1/1 red Devil creature tokens with "When this token dies, it deals 1 damage to
//! any target." They gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::BurnDownTheHouse
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))),
                amount: Amount::Fixed(5),
            },
            &[],
        ),
        Mode::new(
            &sequence(&[
                create_tokens(you(), &DEVIL, 3),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&DEVIL]);
