// Generated from the card store by `just card header`: notes go below the end marker.
//! Lux Artillery {4}
//! Artifact
//!
//! Whenever you cast an artifact creature spell, it gains sunburst. (It enters with a +1/+1 counter
//! on it for each color of mana spent to cast it.)
//! At the beginning of your end step, if there are thirty or more counters among artifacts and
//! creatures you control, this artifact deals 10 damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::grant_spell_ability;

const ARTIFACT_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);
const GRANT_SUNBURST: KeywordEffect = grant_spell_ability(Objects::TriggeredOn, 0);
const ARTIFACTS_AND_CREATURES: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    yours(),
]));

pub static CARD: CardDef = Printed::LuxArtillery
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, ARTIFACT_CREATURE) })
            .effect(&Effect::Keyword(&GRANT_SUNBURST)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::AllCounters(&ARTIFACTS_AND_CREATURES),
                Comparison::AtLeast,
                Amount::Fixed(30),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(10),
            }),
    ])
    .grants(&[Ability::sunburst()])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LUX: &str = Card::LuxArtillery;
    const MYR: &str = Card::SuntouchedMyr;

    /// Nine counters on Lux Artillery itself.
    const NINE: Permanent = Permanent::new(LUX).counters(CounterKind::Charge, 9);

    const TWENTY: Permanent = Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 20);

    /// Thirty counters of two kinds among an artifact and two creatures, one of them an artifact.
    const THIRTY: &[Permanent] = &[
        NINE,
        TWENTY,
        Permanent::new(Prop::ColorlessCreature).counters(CounterKind::PlusOne, 1),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The Myr has sunburst twice, and white and blue were spent on it.
        Scenario::new("The sunburst Lux Artillery gives works beside the spell's own")
            .interaction(&[MYR])
            .hand(P0, &[MYR])
            .battlefield(P0, &[LUX, Card::Plains, Card::Island, Card::Wastes])
            .actions(&[
                ME.casts(MYR),
                Resolve,
                Resolve,
                ME.counters(MYR, CounterKind::PlusOne, 4),
            ]),
        Scenario::new("Thirty counters among artifacts and creatures deal 10 damage")
            .at(1, P0, TurnStep::PostcombatMain)
            .permanents(P0, THIRTY)
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.life(10),
                ME.life(20),
            ]),
        // The land's counter is on neither an artifact nor a creature, and the other player's
        // creature is not yours.
        Scenario::new("Twenty-nine counters do not trigger Lux Artillery")
            .at(1, P0, TurnStep::PostcombatMain)
            .permanents(
                P0,
                &[
                    NINE,
                    TWENTY,
                    Permanent::new(Card::Island).counters(CounterKind::Charge, 5),
                ],
            )
            .permanents(P1, &[TWENTY])
            .actions(&[advance_to(1, TurnStep::End), stack(0), THEM.life(20)]),
        Scenario::new("Lux Artillery deals no damage once fewer than thirty counters are left")
            .at(1, P0, TurnStep::PostcombatMain)
            .permanents(P0, THIRTY)
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                THEM.life(20),
            ]),
        Scenario::new("Lux Artillery deals 10 damage to each of two opponents")
            .seats(3)
            .at(1, P0, TurnStep::PostcombatMain)
            .permanents(P0, THIRTY)
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.life(10),
                Player(P2).life(10),
                ME.life(20),
            ]),
    ];
}
