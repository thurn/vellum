// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiled Serpent {2}{U}
//! Enchantment
//!
//! When an opponent casts a spell, if this permanent is an enchantment, it becomes a 4/4 Serpent
//! creature with "This creature can't attack unless defending player controls an Island."
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeiledSerpent
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Serpent),
                    Modification::Grant(GrantIx::new(0)),
                ],
                Duration::Indefinite,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Subtype(Subtype::Island),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SERPENT: &str = Card::VeiledSerpent;
    const RING: &str = Card::SolRing;

    /// The opponent casts a spell on their turn, and the Serpent's controller's turn follows.
    const WOKEN: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[RING])
        .battlefield(P0, &[SERPENT])
        .hand(P1, &[RING]);

    pub const SCENARIOS: &[Scenario] = &[
        WOKEN
            .titled("Veiled Serpent attacks a player who controls an Island")
            .battlefield(P1, &[Card::Island])
            .actions(&[
                THEM.casts(RING),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SERPENT),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        WOKEN
            .titled("Veiled Serpent can't attack a player without an Island")
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                THEM.casts(RING),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
