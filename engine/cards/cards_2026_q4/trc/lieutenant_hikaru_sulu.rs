// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Hikaru Sulu {2}{G}
//! Legendary Creature — Human Pilot, 3/3
//!
//! Whenever Lieutenant Sulu becomes tapped, he explores. (Reveal the top card of your library. Put
//! that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then
//! put the card back or put it into your graveyard.)
//! {2}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LieutenantHikaruSulu
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&explore(this())),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
