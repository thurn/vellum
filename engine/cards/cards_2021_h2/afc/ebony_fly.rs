// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebony Fly {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {C}.
//! {4}: Roll a d6. Until end of turn, you may have this artifact become an X/X Insect artifact
//! creature with flying, where X is the result.
//! Whenever this artifact attacks, another target attacking creature gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Until end of turn, you may have this artifact become an X/X Insect artifact creature with
/// flying, where X is the result."
static TAKE_WING: Effect = sequence(&[
    Effect::roll_d(6, &[]),
    may(
        you(),
        &modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::ThatMany, &Amount::ThatMany),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Insect),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ),
    ),
]);

pub static CARD: CardDef = Printed::EbonyFly
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&TAKE_WING),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLY: &str = Card::EbonyFly;
    const BOARD: &[&str] = &[FLY, Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ebony Fly becomes a creature of the rolled size and attacks")
            .battlefield(P0, BOARD)
            .rolls(&[4])
            .actions(&[
                ME.activates(FLY, 2),
                Resolve,
                ME.yes(),
                ME.attacks_with(FLY),
                THEM.life(16),
            ]),
        Scenario::new("Ebony Fly may stay an artifact")
            .battlefield(P0, BOARD)
            .rolls(&[4])
            .actions(&[ME.activates(FLY, 2), Resolve, ME.no()]),
    ];
}
