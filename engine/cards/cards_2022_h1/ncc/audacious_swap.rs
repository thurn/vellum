// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacious Swap {3}{R}
//! Instant
//!
//! Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! The owner of target nonenchantment permanent shuffles it into their library, then exiles the top
//! card of their library. If it's a land card, they put it onto the battlefield. Otherwise, they
//! may cast it without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OWNER: Players = owner_of(target());

pub static CARD: CardDef = Printed::AudaciousSwap
    .casting(&[CastingOption::Casualty(2)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::ENCHANTMENT,
        ))))
        .effect(&sequence(&[
            shuffle_into(owner_of(target()), target()),
            exile(top_of_library(&OWNER, 1)),
            if_else(
                Condition::Is(those(), Filter::Types(Types::LAND)),
                &put_onto_battlefield(&onto_battlefield_under(those(), owner_of(target()))),
                &may_cast_on(owner_of(target()), those(), &CastTerms::FREE),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWAP: &str = Card::AudaciousSwap;
    const MOUNTAINS: [&str; 4] = [Card::Mountain; 4];

    // The owner's library holds only copies of the target, so the card on top is known.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a shuffled land is put straight back onto the battlefield")
            .hand(P0, &[SWAP])
            .battlefield(P0, &MOUNTAINS)
            .battlefield(P1, &[Card::Forest])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(SWAP),
                ME.targets(Card::Forest),
                Resolve,
                THEM.controls(Card::Forest, 1),
                THEM.has(Zone::Exile, Card::Forest, 0),
            ]),
        Scenario::new("a shuffled creature's owner may cast it without paying")
            .hand(P0, &[SWAP])
            .battlefield(P0, &MOUNTAINS)
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Prop::Vanilla; 3])
            .actions(&[
                ME.casts(SWAP),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("a declined card stays exiled")
            .hand(P0, &[SWAP])
            .battlefield(P0, &MOUNTAINS)
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Prop::Vanilla; 3])
            .actions(&[
                ME.casts(SWAP),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
