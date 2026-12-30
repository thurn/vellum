//! Which cards counter the spell they target, as the engine knows it
//! ([`Ability::takes_target`]), against their Oracle text: the fact is read from effect
//! data or declared beside a Rust body, and a body nothing declares for would aim at the
//! viewer's own spell unasked (UI Conventions, exception 7).

use vellum_card_store::STORE;
use vellum_cards::{CARDS, names};
use vellum_engine::card::{Ability, Behavior, FaceIx, SpecIx, Takes};

/// Whether `ability` counters what is chosen for one of its targets.
fn counters(ability: &Ability) -> bool {
    if let Some(modal) = ability.modes() {
        return modal.modes.iter().any(|mode| counters(&mode.ability()));
    }
    (0..ability.targets().len()).any(|target| {
        let target = u8::try_from(target).expect("a few targets");
        ability.takes_target(SpecIx::new(target), Takes::Counter)
    })
}

/// Whether `text` says "counter up to [a number] target", as in "Counter up to two target
/// spells."
fn counters_up_to_a_number(text: &str) -> bool {
    (text.split("counter up to ").skip(1)).any(|rest| {
        rest.split_once(' ')
            .is_some_and(|(_, rest)| rest.starts_with("target "))
    })
}

#[test]
fn a_card_counters_its_target_exactly_where_its_text_says_so() {
    let (mut read, mut declared) = (Vec::new(), Vec::new());
    for card in CARDS.cards() {
        let record = STORE.card(card.name).expect("a record for every card");
        // The back of a double-faced token is the initiative's rules, which another definition has.
        let printed_faces = if record.layout == "double_faced_token" {
            &record.faces[..1]
        } else {
            &record.faces[..]
        };
        assert_eq!(
            card.printed_face_ixs().count(),
            printed_faces.len(),
            "{}",
            card.name
        );
        let token_countering: Vec<&Ability> = card
            .tokens
            .iter()
            .flat_map(|token| token.faces)
            .flat_map(|face| face.abilities.iter().chain(face.grants))
            .filter(|a| counters(a))
            .collect();
        let mut printed_counters = false;
        let mut face_counters = false;
        for (index, printed) in card.printed_face_ixs().zip(printed_faces) {
            let text = printed.oracle_text.as_deref().unwrap_or_default();
            let lower = text.to_lowercase();
            let says = lower.contains("counter target")
                || counters_up_to_a_number(&lower)
                || lower.split_once("choose target ").is_some_and(|(_, rest)| {
                    rest.split_once('.').is_some_and(|(target, effect)| {
                        target.ends_with(" spell") && effect.contains("counter the spell")
                    })
                })
                || (lower.contains("target spell")
                    && (lower.contains("counter that spell")
                        || lower.contains("counter the chosen spell")));
            printed_counters |= says;
            let face = card.face(index);
            let countering: Vec<&Ability> = face
                .abilities
                .iter()
                .chain(face.grants)
                .filter(|a| counters(a))
                .collect();
            face_counters |= !countering.is_empty();
            // A card whose token counters spells quotes that text on the card face
            // (for example Mage's Attendant), so check the token's abilities too.
            let found = !countering.is_empty() || (says && !token_countering.is_empty());
            assert_eq!(found, says, "{}: {text:?}", printed.name);
            for ability in countering {
                match ability.body() {
                    Behavior::Data(_) => read.push(card.name),
                    Behavior::Custom(_) => declared.push(card.name),
                }
            }
        }
        assert_eq!(
            face_counters || !token_countering.is_empty(),
            printed_counters,
            "{}",
            card.name
        );
        for ability in token_countering {
            match ability.body() {
                Behavior::Data(_) => read.push(card.name),
                Behavior::Custom(_) => declared.push(card.name),
            }
        }
        if card.shape.has_fuse() {
            // The combined spell has both halves' rules text and no separate Oracle record.
            assert_eq!(
                card.face(FaceIx::FUSED).abilities.iter().any(counters),
                printed_counters,
                "{} cast fused",
                card.name
            );
        }
    }
    // Every card of the pool that counters says so as data: none declares it beside a body.
    assert!(read.contains(&names::COUNTERSPELL), "{read:?}");
    assert!(read.contains(&names::MANA_DRAIN), "{read:?}");
    assert!(declared.is_empty(), "{declared:?}");
}
