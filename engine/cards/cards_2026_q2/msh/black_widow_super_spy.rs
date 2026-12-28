// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Super Spy {1}{B}
//! Legendary Creature — Human Spy Hero, 2/1
//!
//! Menace
//! Whenever Black Widow deals combat damage to a player, that player exiles cards from the top of
//! their library until they exile a nonland card. You may put a +1/+1 counter on Black Widow. If
//! you don't, you may cast the exiled nonland card until end of turn and mana of any type can be
//! spent to cast that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may put a +1/+1 counter on Black Widow."
const MAY_GROW: Effect = may(you(), &add_counters(this(), CounterKind::PlusOne, 1));

pub static CARD: CardDef = Printed::BlackWidowSuperSpy
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::ExileUntil {
            player: that_player(),
            // Counted, so the counter is still offered when no nonland card is left to find.
            matching: ExileMatch::Cards {
                filter: Filter::Not(&Filter::Types(Types::LAND)),
                count: Amount::Fixed(1),
            },
            when_found: &if_else(
                Condition::Compare(
                    Amount::Count(&those()),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                // Each card is held by name, because the choice replaces "those".
                &for_each_object(
                    those(),
                    &sequence(&[
                        MAY_GROW,
                        if_then(
                            Condition::Not(&Condition::Did),
                            &permit_cast(
                                you(),
                                Objects::Each,
                                Duration::EndOfTurn,
                                CastTerms::PLAIN.any_mana(),
                            ),
                        ),
                    ]),
                ),
                &MAY_GROW,
            ),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIDOW: &str = Card::BlackWidowSuperSpy;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "declining the counter lets Black Widow's controller cast the exiled card with any mana",
    )
    .battlefield(P0, &[WIDOW, Card::Swamp, Card::Swamp, Card::Swamp])
    .library(P1, &[Prop::Vanilla, Card::Island, Card::Island])
    .actions(&[
        ME.attacks_with(WIDOW),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.no(),
        ME.casts(Prop::Vanilla),
        Resolve,
        ME.controls(Prop::Vanilla, 1),
    ])];
}
