// Generated from the card store by `just card header`: notes go below the end marker.
//! Disorienting Choice {3}{G}
//! Sorcery
//!
//! For each opponent, choose up to one target artifact or enchantment that player controls. For
//! each permanent chosen this way, its controller may exile it. Then if one or more of the chosen
//! permanents are still on the battlefield, you search your library for up to that many land cards,
//! put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each artifact or enchantment still among the targets.
static CHOSEN: Objects = Objects::Matching(&target(), Filter::Types(PERMANENTS));
const PERMANENTS: Types = Types::ARTIFACT.union(Types::ENCHANTMENT);

pub static CARD: CardDef = Printed::DisorientingChoice
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )
            .for_each_opponent(),
        )
        .effect(&sequence(&[
            controllers_may_collect(
                each_opponent(),
                &target(),
                Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
            ),
            exile(those()),
            if_then(
                Condition::Compare(
                    Amount::Count(&CHOSEN),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &Effect::Search {
                    player: Players::You,
                    filter: land(),
                    count: Amount::Count(&CHOSEN),
                    found: Found::OntoBattlefieldTapped,
                },
            ),
        ]))])
    .card();
