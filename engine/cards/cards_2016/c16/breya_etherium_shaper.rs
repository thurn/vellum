// Generated from the card store by `just card header`: notes go below the end marker.
//! Breya, Etherium Shaper {W}{U}{B}{R}
//! Legendary Artifact Creature — Human, 4/4
//!
//! When Breya enters, create two 1/1 blue Thopter artifact creature tokens with flying.
//! {2}, Sacrifice two artifacts: Choose one —
//! • Breya deals 3 damage to target player or planeswalker.
//! • Target creature gets -4/-4 until end of turn.
//! • You gain 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Breya, Etherium Shaper
static THOPTER: CardDef = Token::ThopterTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BreyaEtheriumShaper
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 2)),
        Ability::activated_modal(
            Cost::of(
                mana("{2}"),
                &[CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2)],
            ),
            &Modal::choose_one(&[
                Mode::new(
                    &deal_damage_to_any_target(3),
                    &[TargetSpec::one(
                        TargetKind::PermanentOrPlayer,
                        Filter::Types(Types::PLANESWALKER),
                    )],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-4, -4)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(&gain_life(you(), 5), &[]),
            ]),
        ),
    ])
    .card()
    .creating(&[&THOPTER]);
