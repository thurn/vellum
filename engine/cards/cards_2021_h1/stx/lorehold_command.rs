// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Command {3}{R}{W}
//! Instant
//!
//! Choose two —
//! • Create a 3/2 red and white Spirit creature token.
//! • Creatures you control get +1/+0 and gain indestructible and haste until end of turn.
//! • Lorehold Command deals 3 damage to any target. Target player gains 3 life.
//! • Sacrifice a permanent, then draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Lorehold Command
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::LoreholdCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&create_tokens(you(), &SPIRIT, 1), &[]),
            Mode::new(
                &modify(
                    permanents(creature_you_control()),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &sequence(&[
                    deal_damage_to_any_target(3),
                    gain_life(nth_target_player(1), 3),
                ]),
                &[TargetSpec::any_target(), TargetSpec::player()],
            ),
            Mode::new(
                &sequence(&[sacrifice_chosen(you(), Filter::Any, 1), draw(you(), 2)]),
                &[],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
