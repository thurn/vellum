// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Lurker {2}{B}
//! Creature — Horror, 3/2
//!
//! When this creature enters, empower Jace 1.
//! Planeswalkers you control aren't put into their owners' graveyards for having 0 loyalty.
//! Planeswalkers you control have "[+2]: This planeswalker deals 1 damage to each opponent and you
//! gain 1 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Planeswalkers you control".
const YOUR_PLANESWALKERS: Filter = Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()]);

pub static CARD: CardDef = Printed::SanctumLurker
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(1))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(YOUR_PLANESWALKERS),
                rule: PermanentRule::SurvivesZeroLoyalty,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOUR_PLANESWALKERS),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .grants(&[Ability::loyalty(2).effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        gain_life(you(), 1),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LURKER: &str = Card::SanctumLurker;
    const TOKEN: &str = JACE_TOKEN.name;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Jace token stays with no loyalty until Sanctum Lurker leaves")
                .battlefield(P0, &[LURKER])
                .permanents(
                    P0,
                    &[Permanent::token(TOKEN).counters(CounterKind::Loyalty, 1)],
                )
                .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
                .hand(P1, &[Prop::Removal])
                .actions(&[
                    ME.activates(TOKEN, 0),
                    ME.controls(TOKEN, 1),
                    ME.has_loyalty(TOKEN, 0),
                    THEM.casts(Prop::Removal),
                    THEM.targets(LURKER),
                    Resolve,
                    ME.has(Zone::Hand, LURKER, 1),
                    ME.controls(TOKEN, 0),
                ]),
        ];
}
