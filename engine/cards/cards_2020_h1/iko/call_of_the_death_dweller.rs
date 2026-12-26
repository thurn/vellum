// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Death-Dweller {2}{B}
//! Sorcery
//!
//! Return up to two target creature cards with total mana value 3 or less from your graveyard to
//! the battlefield. Put a deathtouch counter on either of them. Then put a menace counter on either
//! of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const ONE: Prompt = Prompt::new(Purpose::Choose).most(1);

pub static CARD: CardDef = Printed::CallOfTheDeathDweller
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
            )
            .total_at_most(Stat::ManaValue, &Amount::Fixed(3)),
        )
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                linked: true,
                ..onto_battlefield(target())
            }),
            // "Either of them": each counter goes on one of the creatures returned, chosen
            // for it, and both may go on the same one.
            choose(you(), Objects::PutOntoBattlefieldWithThis, ONE),
            add_counters(those(), CounterKind::Deathtouch, 1),
            choose(you(), Objects::PutOntoBattlefieldWithThis, ONE),
            add_counters(those(), CounterKind::Menace, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
