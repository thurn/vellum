// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Lash {2}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep—Exile the top card of your library. (At the beginning of your upkeep, put an
//! age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age
//! counter on it.)
//! When a player doesn't pay this enchantment's cumulative upkeep, that player exiles all cards
//! from their library.
//! Exile the top card of your library: Prevent the next 1 damage that would be dealt to you this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

static EXILE_TOP: Effect = exile(top_of_library(&Players::You, 1));
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &EXILE_TOP,
    limit: UpkeepLimit::OnceEach(cards_in(Zone::Library, &Players::You, Filter::Any)),
}));

pub static CARD: CardDef = Printed::ThoughtLash
    .abilities(&[
        Ability::cumulative_upkeep_action(&UPKEEP),
        Ability::triggered(&Trigger::of(
            TriggerEvent::CumulativeUpkeepUnpaid,
            Subject::This,
        ))
        .effect(&exile(cards_in(Zone::Library, &Players::You, Filter::Any))),
        Ability::activated(Cost::of_parts(&[CostPart::ExileTop(1)]))
            .effect(&prevent_next_damage(Recipients::Players(Players::You), 1)),
    ])
    .card();
