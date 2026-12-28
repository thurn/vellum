// Generated from the card store by `just card header`: notes go below the end marker.
//! Craftwork Crusher {3}{R}{R}{G}{G}
//! Artifact Creature — Boar Construct, 7/5
//!
//! Trample
//! When this creature enters, choose two —
//! • This creature deals 4 damage to target creature or planeswalker.
//! • Create a 2/2 colorless Wizard Soldier creature token named Cadet.
//! • Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Craftwork Crusher
static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::CraftworkCrusher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::exactly(2),
            &[
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(4),
                    },
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::PLANESWALKER),
                        ]),
                    )],
                ),
                Mode::new(&create_tokens(you(), &CADET, 1), &[]),
                Mode::new(&draw(you(), 1), &[]),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&CADET]);
