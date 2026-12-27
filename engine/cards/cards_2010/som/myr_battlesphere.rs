// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Battlesphere {7}
//! Artifact Creature — Myr Construct, 4/7
//!
//! When this creature enters, create four 1/1 colorless Myr artifact creature tokens.
//! Whenever this creature attacks, you may tap X untapped Myr you control. If you do, this creature
//! gets +X/+0 until end of turn and deals X damage to the player or planeswalker it's attacking.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Myr Battlesphere
static MYR: CardDef = Token::MyrToken.card();
/// The Myr this ability tapped. `Amount::ThatMany` would count what the pump changed instead.
const TAPPED: Amount = Amount::Count(&Objects::Tapped);
pub static CARD: CardDef = Printed::MyrBattlesphere
    .abilities(&[
        when_enters(&create_tokens(you(), &MYR, 4)),
        whenever_attacks(&sequence(&[
            choose_any_number(
                you(),
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Myr),
                    yours(),
                    Filter::Not(&Filter::Tapped),
                ])),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
            modify(
                this(),
                &[Modification::plus_pt_by(&TAPPED, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::AttackedByThis,
                amount: TAPPED,
            },
        ])),
    ])
    .card()
    .creating(&[&MYR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BATTLESPHERE: &str = Card::MyrBattlesphere;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Myr Battlesphere gets +1/+0 and deals 1 damage for each Myr tapped")
                .interaction(&[Card::SilverMyr, Card::UniversalAutomaton])
                .battlefield(
                    P0,
                    &[BATTLESPHERE, Card::SilverMyr, Card::UniversalAutomaton],
                )
                .actions(&[
                    ME.attacks_with(BATTLESPHERE),
                    ME.done_attacking(),
                    Resolve,
                    ME.picks_up_to(Card::SilverMyr),
                    ME.picks_up_to(Card::UniversalAutomaton),
                    advance_to(1, TurnStep::PostcombatMain),
                    // 6 combat damage and 2 from the ability.
                    THEM.life(12),
                ]),
        ];
}
