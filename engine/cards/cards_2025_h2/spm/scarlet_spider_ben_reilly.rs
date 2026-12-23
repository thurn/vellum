// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarlet Spider, Ben Reilly {1}{R}{G}
//! Legendary Creature — Spider Human Hero, 4/3
//!
//! Web-slinging {R}{G} (You may cast this spell for {R}{G} if you also return a tapped creature you
//! control to its owner's hand.)
//! Trample
//! Sensational Save — If Scarlet Spider was cast using web-slinging, he enters with X +1/+1
//! counters on him, where X is the mana value of the returned creature.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarletSpiderBenReilly
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{R}{G}"),
    )])
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::ManaValue(Objects::Paid(CostAction::ReturnToHand)),
    ))
    .only_if(&Condition::Paid(CastingKind::WebSlinging))])
    .flavor_words(&[FlavorWord::new(0, "Sensational Save")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIDER: &str = Card::ScarletSpiderBenReilly;

    pub const SCENARIOS: &[Scenario] = &[
        // Cast for its mana cost, nothing is returned and it enters with no counters.
        Scenario::new("cast for its mana cost it enters with no counters")
            .battlefield(P0, &[Card::Mountain, Card::Forest, Card::Forest])
            .permanents(P0, &[Permanent::new(Card::GrizzlyBears).tapped()])
            .hand(P0, &[SPIDER])
            .actions(&[
                ME.casts(SPIDER),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.pt(SPIDER, 4, 3),
            ]),
    ];
}
