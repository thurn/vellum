// Generated from the card store by `just card header`: notes go below the end marker.
//! Waking the Trolls {4}{R}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target land.
//! II — Put target land card from a graveyard onto the battlefield under your control.
//! III — Choose target opponent. If they control fewer lands than you, create a number of 4/4 green
//! Troll Warrior creature tokens with trample equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static TROLL_WARRIOR: CardDef = Token::TrollWarriorToken.keywords(Keywords::TRAMPLE).card();

const THEIR_LANDS: Amount = Amount::Count(&permanents_controlled_by(
    &target_player(),
    Filter::Types(Types::LAND),
));
const YOUR_LANDS: Amount = Amount::Count(&permanents_controlled_by(
    &Players::You,
    Filter::Types(Types::LAND),
));

pub static CARD: CardDef = Printed::WakingTheTrolls
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::LAND),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                under: Some(you()),
                ..onto_battlefield(target())
            })),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&if_then(
                Condition::Compare(THEIR_LANDS, Comparison::LessThan, YOUR_LANDS),
                &create_tokens_arriving(
                    you(),
                    &TROLL_WARRIOR,
                    Amount::Difference(&YOUR_LANDS, &THEIR_LANDS),
                    Arrival::NONE,
                ),
            )),
    ])
    .card()
    .creating(&[&TROLL_WARRIOR]);
