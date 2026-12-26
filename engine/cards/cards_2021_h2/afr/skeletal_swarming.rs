// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Swarming {3}{B}{G}
//! Enchantment
//!
//! Each Skeleton you control has trample, attacks each combat if able, and gets +X/+0, where X is
//! the number of other Skeletons you control.
//! At the beginning of your end step, create a tapped 1/1 black Skeleton creature token. If a
//! creature died this turn, create two of those tokens instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skeletal Swarming
static SKELETON: CardDef = Token::SkeletonToken.card();

const YOUR_SKELETONS: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Skeleton), yours()]));

/// "The number of other Skeletons you control", which leaves out the Skeleton that gets the bonus.
static OTHER_SKELETONS: Amount = Amount::Count(&Objects::ExceptThose(&YOUR_SKELETONS));

pub static CARD: CardDef = Printed::SkeletalSwarming
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: YOUR_SKELETONS,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::plus_pt_by(&OTHER_SKELETONS, &Amount::Fixed(0)),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(YOUR_SKELETONS),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &create_tapped_tokens(you(), &SKELETON, 2),
            &create_tapped_tokens(you(), &SKELETON, 1),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .flavor_words(&[FlavorWord::instead_last(2, "")])
    .card()
    .creating(&[&SKELETON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWARMING: &str = Card::SkeletalSwarming;
    const SKELETON: &str = "Skeleton Token";
    const DRUDGE: &str = Card::DrudgeSkeletons;
    const REASSEMBLING: &str = Card::ReassemblingSkeleton;

    pub const SCENARIOS: &[Scenario] = &[
        // An opponent's Skeleton neither gets the bonus nor adds to it.
        Scenario::new("Skeletal Swarming counts the other Skeletons for each Skeleton")
            .interaction(&[DRUDGE, REASSEMBLING])
            .battlefield(P0, &[SWARMING, DRUDGE, REASSEMBLING, Card::GrizzlyBears])
            .battlefield(P1, &[DRUDGE])
            .actions(&[
                ME.pt(DRUDGE, 2, 1),
                ME.pt(REASSEMBLING, 2, 1),
                ME.pt(Card::GrizzlyBears, 2, 2),
                THEM.pt(DRUDGE, 1, 1),
            ]),
        Scenario::new("Skeletal Swarming makes two Skeletons if a creature died this turn")
            .interaction(&[Card::Shock])
            .battlefield(P0, &[SWARMING, Card::Mountain])
            .battlefield(P1, &[Card::GrizzlyBears])
            .hand(P0, &[Card::Shock])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.tapped(SKELETON, 2),
                ME.token_pt(SKELETON, 2, 1),
            ]),
    ];
}
