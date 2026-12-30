// Generated from the card store by `just card header`: notes go below the end marker.
//! Discordant Dirge {3}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {B}, Sacrifice this enchantment: Look at target opponent's hand and choose up to X cards from
//! it, where X is the number of verse counters on this enchantment. That player discards those
//! cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscordantDirge
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                look_at(you(), hand_of(&target_player())),
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                    count: Amount::Counters(Objects::This, CounterKind::Verse),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                discard_cards(those()),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
