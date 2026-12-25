// Generated from the card store by `just card header`: notes go below the end marker.
//! Case File Auditor {2}{W}
//! Creature — Human Detective, 1/4
//!
//! When this creature enters and whenever you solve a Case, look at the top six cards of your
//! library. You may reveal an enchantment card from among them and put it into your hand. Put the
//! rest on the bottom of your library in a random order.
//! You may spend mana as though it were mana of any color to cast Case spells.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Act;

const SOLVES: Trigger = Trigger::player_acts(Players::You, Acts::of(Act::SolvesCase));

pub static CARD: CardDef = Printed::CaseFileAuditor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&SOLVES)).effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ENCHANTMENT))),
            LibraryOrder::Random,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColorToCast(Filter::Subtype(Subtype::Case)),
            when: When::AsUsual,
        }),
    ])
    .card();
