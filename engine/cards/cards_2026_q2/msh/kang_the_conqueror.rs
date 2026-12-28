// Generated from the card store by `just card header`: notes go below the end marker.
//! Kang the Conqueror {2}{U}{U}
//! Legendary Creature — Human Villain, 4/5
//!
//! Flying
//! Power-up — {5}{U}{U}{U}: Put a +1/+1 counter on Kang. Take an extra turn after this one. During
//! that turn, power-up abilities can't be activated. (Activate each power-up ability only once.
//! Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;
use vellum_card::effect::ExtraTurn;

/// "During that turn, power-up abilities can't be activated."
static NO_POWER_UPS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ActivateAbilities {
        sources: AbilitySources::PowerUp,
        mana_abilities: true,
    },
    when: When::Never,
};

static TURN: KeywordEffect = KeywordEffect::ExtraTurn(ExtraTurn {
    player: Players::You,
    rule: &NO_POWER_UPS,
    delayed: None,
});

pub static CARD: CardDef = Printed::KangTheConqueror
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{U}{U}{U}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            extra_turn_with_rule(&TURN),
        ]))])
    .card();
