// Generated from the card store by `just card header`: notes go below the end marker.
//! Season of the Bold {3}{R}{R}
//! Sorcery
//!
//! Choose up to five {P} worth of modes. You may choose the same mode more than once.
//! {P} — Create a tapped Treasure token.
//! {P}{P} — Exile the top two cards of your library. Until the end of your next turn, you may play
//! them.
//! {P}{P}{P} — Until the end of your next turn, whenever you cast a spell, Season of the Bold deals
//! 2 damage to up to one target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static MODAL: Modal = Modal::choose(
    ModeCount::pawprints(5),
    &[
        Mode::new(&create_tapped_tokens(you(), &TREASURE, 1), &[]).pawprints(1),
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        )
        .pawprints(2),
        Mode::new(&grant_trigger(1), &[]).pawprints(3),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::SeasonOfTheBold
    .abilities(&[
        Ability::modal(&MODAL),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).until(Duration::EndOfYourNextTurn),
        )
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        }),
    ])
    .card()
    .creating(&[&TREASURE]);
