// Generated from the card store by `just card header`: notes go below the end marker.
//! Agility Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {3}, {T}: Up to X target creatures you control each gain haste until end of turn and can't be
//! blocked this turn except by creatures with haste, where X is the number of Bobbleheads you
//! control as you activate this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOBBLEHEADS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Bobblehead),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AgilityBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::up_to_amount(
                &BOBBLEHEADS,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &blocked_by(
                        target(),
                        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
                    ),
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AGILITY: &str = Card::AgilityBobblehead;
    const CHARISMA: &str = Card::CharismaBobblehead;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Agility Bobblehead counts Bobbleheads as it's activated")
                .battlefield(
                    P0,
                    &[
                        AGILITY,
                        CHARISMA,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        BEARS,
                        LIONS,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[Card::Shatter])
                .interaction(&[CHARISMA, Card::Shatter, LIONS])
                .actions(&[
                    ME.activates(AGILITY, 1),
                    ME.deciding(DecisionKind::TargetCount, 3),
                    ME.target_count(2),
                    ME.targets(BEARS),
                    ME.casts(Card::Shatter),
                    ME.targets(CHARISMA),
                    Resolve,
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    ME.attacks_with(LIONS),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                ]),
        ];
}
