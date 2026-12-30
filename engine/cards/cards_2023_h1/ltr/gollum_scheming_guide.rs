// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum, Scheming Guide {1}{B}
//! Legendary Creature — Halfling Horror, 2/1
//!
//! Whenever Gollum attacks, look at the top two cards of your library, put them back in any order,
//! then choose land or nonland. An opponent guesses whether the top card of your library is the
//! chosen kind. Reveal that card. If they guessed right, remove Gollum from combat. Otherwise, you
//! draw a card and Gollum can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Gollum can't be blocked this turn."
static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::This),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::GollumSchemingGuide
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        reorder_top(you(), 2),
        guess_land_or_nonland(),
        if_else(
            Condition::Did,
            &Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                this(),
            ))),
            &sequence(&[
                draw(you(), 1),
                change_rule(&UNBLOCKABLE, Duration::EndOfTurn),
            ]),
        ),
    ]))])
    .card();
