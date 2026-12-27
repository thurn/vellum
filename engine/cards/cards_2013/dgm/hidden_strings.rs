// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Strings {1}{U}
//! Sorcery
//!
//! You may tap or untap target permanent, then you may tap or untap another target permanent.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenStrings
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::Any),
            TargetSpec::permanent(Filter::Any).distinct(),
        ])
        .effect(&sequence(&[
            may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ),
            may(
                you(),
                &if_else(
                    Condition::Is(nth_target(1), Filter::Tapped),
                    &Effect::Untap(nth_target(1)),
                    &Effect::Tap(nth_target(1)),
                ),
            ),
            cipher(),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRINGS: &str = Card::HiddenStrings;
    const FLIER: &str = Prop::Flier;

    /// Player 0 can cast the spell and controls a flier.
    const fn setup(title: &'static str) -> Scenario {
        Scenario::new(title)
            .hand(P0, &[STRINGS])
            .battlefield(P0, &[Card::Island, Card::Island, FLIER])
            .battlefield(P1, &[Card::Forest, Card::Swamp])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The two Islands paid for the spell, so nothing is left to pay for the copy.
        setup("the encoded card is copied and cast free as its creature hits").actions(&[
            ME.casts(STRINGS),
            ME.targets(Card::Forest),
            ME.targets(Card::Swamp),
            Resolve,
            ME.no(),
            ME.yes(),
            ME.picks_up_to(FLIER),
            ME.has(Zone::Exile, STRINGS, 1),
            ME.has(Zone::Graveyard, STRINGS, 0),
            THEM.tapped(Card::Forest, 0),
            THEM.tapped(Card::Swamp, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRINGS),
            ME.targets(Card::Forest),
            ME.targets(FLIER),
            Resolve,
            ME.yes(),
            ME.yes(),
            // The copy is no card, so it asks for no creature and ceases to exist.
            advance_to(1, TurnStep::EndOfCombat),
            THEM.tapped(Card::Forest, 1),
            ME.tapped(FLIER, 0),
            ME.has(Zone::Exile, STRINGS, 1),
            ME.has(Zone::Graveyard, STRINGS, 0),
        ]),
        setup("the card may be put into the graveyard instead of encoded").actions(&[
            ME.casts(STRINGS),
            ME.targets(Card::Forest),
            ME.targets(Card::Swamp),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.done_picking(),
            ME.has(Zone::Graveyard, STRINGS, 1),
            ME.has(Zone::Exile, STRINGS, 0),
            THEM.tapped(Card::Forest, 1),
            THEM.tapped(Card::Swamp, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(1, TurnStep::CombatDamage),
            stack(0),
        ]),
    ];
}
