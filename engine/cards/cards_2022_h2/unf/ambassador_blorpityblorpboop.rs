// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambassador Blorpityblorpboop {3}{G}{U}
//! Legendary Creature — Alien Advisor Guest, 3/3
//!
//! When Ambassador Blorpityblorpboop enters, you get {TK}{TK}{TK}, then you may put a sticker on a
//! nonland permanent you own.
//! At the beginning of each combat, you may have Ambassador Blorpityblorpboop's base power become
//! equal to the total power of all stickers on permanents you control and its base toughness become
//! equal to those stickers' total toughness.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanents you control".
static YOURS: Objects = permanents(Filter::Whose(&Players::You));

pub static CARD: CardDef = Printed::AmbassadorBlorpityblorpboop
    .abilities(&[
        when_enters(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 3),
            may_put_sticker(nonland_permanent_you_own()),
        ])),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&may(
            you(),
            &modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::StickerTotal {
                        on: &YOURS,
                        toughness: false,
                    },
                    &Amount::StickerTotal {
                        on: &YOURS,
                        toughness: true,
                    },
                )],
                Duration::Indefinite,
            ),
        )),
    ])
    .card();
