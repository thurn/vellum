// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Parley {5}{B}{B}
//! Sorcery
//!
//! Exile up to five target creature cards from graveyards. An opponent separates those cards into
//! two piles. Put all cards from the pile of your choice onto the battlefield under your control
//! and the rest into their owners' graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneyardParley
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            5,
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::Choice(ChoiceEffect::SeparateObjects {
                objects: Objects::Those,
                separator: Players::EachOpponent,
                chooser: Players::You,
                chosen_zone: Zone::Battlefield,
                chosen_under_chooser: true,
                other_zone: Zone::Graveyard,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARLEY: &str = Card::BoneyardParley;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Boneyard Parley returns the chosen pile and buries the other")
                .interaction(&[GIANT])
                .battlefield(P0, &[Card::Swamp; 7])
                .hand(P0, &[PARLEY, Card::Island])
                .graveyard(P0, &[BEARS])
                .graveyard(P1, &[GIANT])
                .actions(&[
                    ME.casts(PARLEY),
                    ME.target_count(2),
                    ME.targets(BEARS),
                    Resolve,
                    THEM.picks_up_to(GIANT),
                    THEM.done_picking(),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.controls(GIANT, 1),
                    ME.has(Zone::Graveyard, BEARS, 1),
                ]),
        ];
}
