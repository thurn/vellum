// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of Obedience {4}
//! Artifact
//!
//! {X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X
//! cards have been put into their graveyard this way, whichever comes first. If one or more
//! creature cards were put into that graveyard this way, sacrifice this artifact and put one of
//! them onto the battlefield under your control. X can't be 0.
// End of the generated card header.

use crate::prelude::*;

/// The creature cards among those that reached the graveyard.
const CREATURES: Objects = Objects::Matching(&Objects::Milled, Filter::Types(Types::CREATURE));
/// Those of them still there to be put onto the battlefield.
const STILL_THERE: Objects = Objects::Matching(&CREATURES, Filter::InZone(Zone::Graveyard));

static OBEY: Effect = sequence(&[
    Effect::Keyword(&KeywordEffect::MillUntil {
        player: target_player(),
        filter: &Filter::Types(Types::CREATURE),
        most: Amount::X,
    }),
    if_then(
        Condition::Compare(
            Amount::Count(&CREATURES),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &sequence(&[
            sacrifice(this()),
            choose(you(), STILL_THERE, Prompt::new(Purpose::Choose).most(1)),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::HelmOfObedience
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .x_not_zero()
            .target(&TargetSpec::opponent())
            .effect(&OBEY)],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
