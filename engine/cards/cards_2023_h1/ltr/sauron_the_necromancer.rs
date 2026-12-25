// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron, the Necromancer {3}{B}{B}
//! Legendary Creature — Avatar Horror, 4/4
//!
//! Menace
//! Whenever Sauron attacks, exile target creature card from your graveyard. Create a tapped and
//! attacking token that's a copy of that card, except it's a 3/3 black Wraith with menace. At the
//! beginning of the next end step, exile that token unless Sauron is your Ring-bearer.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

const END_STEP: Trigger = Trigger::step(TurnStep::End, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::SauronTheNecromancer
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            exile(target()),
            create_copies_arriving(
                you(),
                those(),
                Amount::Fixed(1),
                Some(ExceptIx::new(0)),
                &Arrival::attacking(Players::EachOpponent),
            ),
            delay_with(1, those()),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), Filter::Owned(&Players::You)]),
        )),
        Ability::triggered(&END_STEP).effect(&if_then(
            Condition::Not(&Condition::Is(this(), Filter::RingBearer(&Players::You))),
            &exile(carried_object()),
        )),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(3, 3),
        CopyChange::Colors(ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Wraith),
        CopyChange::AddKeywords(Keywords::MENACE),
    ])])
    .card();
