// Generated from the card store by `just card header`: notes go below the end marker.
//! Incite Hysteria {2}{R}
//! Sorcery
//!
//! Radiance — Until end of turn, target creature and each other creature that shares a color with
//! it gain "This creature can't block."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::InciteHysteria
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            RADIANCE,
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The granted "can't block" is read by the declaration of blockers, of another player's
        // creature that shares a color and not of the attacker.
        Scenario::new("Incite Hysteria keeps a creature of the target's color from blocking")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::SavannahLions,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[Card::InciteHysteria])
            .actions(&[
                ME.casts(Card::InciteHysteria),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.passes(),
                ME.attacks_with(Card::SavannahLions),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
