// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaotic Transformation {5}{R}
//! Sorcery
//!
//! Exile up to one target artifact, up to one target creature, up to one target enchantment, up to
//! one target planeswalker, and/or up to one target land. For each permanent exiled this way, its
//! controller reveals cards from the top of their library until they reveal a card that shares a
//! card type with it, puts that card onto the battlefield, then shuffles.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The five targets, exiled together. An artifact creature may be the target of two of them, and
/// is one permanent exiled this way.
const ALL_TARGETS: Objects = Objects::And(
    &target(),
    &Objects::And(
        &nth_target(1),
        &Objects::And(
            &nth_target(2),
            &Objects::And(&nth_target(3), &nth_target(4)),
        ),
    ),
);

pub static CARD: CardDef = Printed::ChaoticTransformation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&sequence(&[
            exile(ALL_TARGETS),
            for_each_object(
                those(),
                &reveal_until_then(
                    controller_of(Objects::Each),
                    Filter::SharesCardTypeWith(&Objects::Each),
                    &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAOTIC: &str = Card::ChaoticTransformation;
    const FACTORY: &str = Card::MishrasFactory;
    const LORD: &str = Card::UrzaLordProtector;
    const STONE: &str = Card::TheMightstoneAndWeakstone;
    /// An artifact with no ability that would act as it enters.
    const ANOTHER_ARTIFACT: &str = Prop::ColorlessCreature;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // See CR 115.3: two instances of the word "target" may choose one object, which is one
        // permanent exiled this way.
        Scenario::new("an artifact creature that is two targets is replaced once")
            .hand(P0, &[CHAOTIC])
            .battlefield(P0, &[MOUNTAIN; 6])
            .battlefield(P1, &[Prop::ColorlessCreature])
            .library(
                P1,
                &[Card::Island, Prop::Equipment, Prop::Vanilla, Prop::Flier],
            )
            .actions(&[
                ME.casts(CHAOTIC),
                ME.target_count(1),
                ME.target_count(1),
                ME.target_count(0),
                Resolve,
                THEM.has(Zone::Exile, Prop::ColorlessCreature, 1),
                THEM.controls(Prop::Equipment, 1),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 0),
                THEM.has_cards(Zone::Library, 3),
            ]),
        // See CR 608.2h: the exiled land was an artifact creature as it last existed.
        Scenario::new("an animated land may be replaced by a creature")
            .interaction(&[FACTORY])
            .hand(P0, &[CHAOTIC])
            .permanents(P0, &[Permanent::new(FACTORY).tapped()])
            .battlefield(P0, &[MOUNTAIN; 7])
            .library(P0, &[Prop::Sorcery, Prop::Vanilla, Card::Forest])
            .actions(&[
                ME.activates(FACTORY, 1),
                Resolve,
                ME.casts(CHAOTIC),
                ME.target_count(0),
                ME.target_count(1),
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Exile, FACTORY, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Card::Forest, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
        // "Its controller" is who controlled it as it was exiled, not its owner. The opponent's
        // own creature is replaced from their library in the same resolution.
        Scenario::new("a stolen artifact is replaced from the library of who stole it")
            .hand(P0, &[CHAOTIC, Prop::Thief])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                ],
            )
            .battlefield(P1, &[Prop::Equipment, Prop::GreenCreature])
            .library(P0, &[ANOTHER_ARTIFACT, Card::Forest])
            .library(P1, &[Card::Island, Prop::Vanilla])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Prop::Thief,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.x(1),
                Resolve,
                Resolve,
                ME.controls(Prop::Equipment, 1),
                ME.casts(CHAOTIC),
                ME.target_count(1),
                ME.target_count(1),
                ME.targets(Prop::GreenCreature),
                ME.target_count(0),
                Resolve,
                THEM.has(Zone::Exile, Prop::Equipment, 1),
                THEM.has(Zone::Exile, Prop::GreenCreature, 1),
                ME.controls(ANOTHER_ARTIFACT, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // Ruling: a player who controlled several of the permanents chooses which to consider
        // first. The artifact creature on top is taken for the creature, so the Equipment finds
        // nothing.
        Scenario::new("the controller chooses which of their permanents is replaced first")
            .hand(P0, &[CHAOTIC])
            .battlefield(P0, &[MOUNTAIN; 6])
            .battlefield(P1, &[Prop::Equipment, Prop::GreenCreature])
            .library(P1, &[ANOTHER_ARTIFACT, Card::Island, Prop::Vanilla])
            .actions(&[
                ME.casts(CHAOTIC),
                ME.target_count(1),
                ME.target_count(1),
                ME.target_count(0),
                Resolve,
                THEM.picks(Prop::GreenCreature),
                THEM.controls(ANOTHER_ARTIFACT, 1),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        // See CR 713.8e: both cards of a melded permanent go to exile, and it was one permanent,
        // a planeswalker and no artifact.
        Scenario::new("a melded planeswalker is replaced once")
            .interaction(&[LORD, STONE])
            .hand(P1, &[CHAOTIC])
            .permanents(P0, &[Permanent::new(LORD), Permanent::new(STONE).tapped()])
            .battlefield(P0, &[MOUNTAIN; 7])
            .battlefield(P1, &[MOUNTAIN; 6])
            .library(P0, &[Prop::Equipment, Prop::Planeswalker, Prop::Vanilla])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.activates(LORD, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CHAOTIC),
                THEM.target_count(1),
                THEM.target_count(0),
                Resolve,
                ME.has(Zone::Exile, LORD, 1),
                ME.has(Zone::Exile, STONE, 1),
                ME.controls(Prop::Planeswalker, 1),
                ME.controls(Prop::Equipment, 0),
                ME.controls(Prop::Vanilla, 0),
            ]),
    ];
}
