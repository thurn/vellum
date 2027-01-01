//! The aura round a mythic rare spell on the stack, and the burst it leaves as it goes, as the
//! player sees them in the Enhanced tier: drawn for a mythic and for no other rarity, kept while
//! the spell waits on the stack even when the script that cast it also resolves it, and played
//! once as it leaves. The water round a spell with a waterbend cost, and the wave it leaves, keep
//! the same times.

use app_client::driver::{Duration, Page, Recording};
use kit_frame::frame::{Draw, Frame, Vfx};
use kit_ui::input::{Size, Tier};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_protocol::GameUpdate;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::{CardType, Side, StackItem, Why, ZoneName};
use vellum_protocol::script::{Act, Subject, Table, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder, timing};

/// The VFX records of `frame` that draw `kind`.
fn drawn(frame: &Frame, kind: Vfx) -> usize {
    (frame.draws.iter())
        .filter(|draw| draw.is_vfx() && draw.uv[0] == kind as u16)
        .count()
}

/// A page that plays `name`, a sorcery, cast from its owner's hand and resolved into the
/// graveyard in one script: the spell flies to the stack, waits there, and then fades away.
fn cast_and_resolved(name: &str) -> Page {
    cast_for(name, None)
}

/// The same with a waterbend cost, or without, as `taps_to_pay` says.
fn cast_for(name: &str, taps_to_pay: Option<bool>) -> Page {
    let mut builder = ViewBuilder::new();
    for land in ["Island", "Plains"] {
        builder.card(ZoneName::Battlefield, Side::YOU, land).types = vec![CardType::Land];
    }
    let spell = builder.card(ZoneName::Hand, Side::YOU, name);
    spell.types = vec![CardType::Sorcery];
    let slot = spell.slot;
    builder.script(ScriptBuilder::reset().build());
    let before = builder.update();

    let mut view = before.view.clone();
    let record = |view: &mut vellum_protocol::protocol::PlayerView, zone| {
        let object = (view.objects.iter_mut())
            .find(|object| object.slot == slot)
            .expect("the spell is in the view");
        object.zone = zone;
        object.clone()
    };
    let item = StackItem::Spell {
        slot,
        targets: Vec::new(),
        x: Some(0),
        paid: Vec::new(),
        taps_to_pay,
        count: 1,
    };
    let on_stack = record(&mut view, ZoneName::Stack);
    let gone = record(&mut view, ZoneName::Graveyard);
    view.players.you_mut().graveyard.push(slot);
    let mut script = ScriptBuilder::default()
        .beat([Act::Fly {
            from: ZoneName::Hand,
            why: Why::Cast,
            object: on_stack,
            at: None,
            item: Some(item),
            origin: None,
        }])
        .beat([Act::Vanish {
            subject: Subject::Object { slot },
            from: ZoneName::Stack,
            why: Why::Resolve,
            object: Some(gone),
            at: None,
        }])
        .build();
    let computed = time_script(&script, &Table::of(&before.view));
    script.timing = vec![timing(400.0), timing(350.0)];
    if taps_to_pay.is_some() {
        script.timing[1].effects.clone_from(&computed[1].effects);
    }
    view.script = Some(script);
    let after = GameUpdate {
        session: before.session,
        view,
    };
    let mut messages = vec![
        FixtureMessage::game_update(&before),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: 1440.0,
            height: 900.0,
        },
    )
    .expect("the views can be read")
    .with_tier(Tier::Enhanced)
}

/// For each 10 ms frame of `page` until it ends, how many aura and burst records it draws.
fn played(page: &mut Page) -> Vec<(usize, usize)> {
    played_with(page, Vfx::PrismaticAura, Vfx::PrismaticOutro)
}

/// For each 10 ms frame of `page` until it ends, how many records of `lasting` and of `leaving`
/// it draws.
fn played_with(page: &mut Page, lasting: Vfx, leaving: Vfx) -> Vec<(usize, usize)> {
    let mut frames = Vec::new();
    for _ in 0..400 {
        page.step(Duration::from_millis(10));
        let frame = page.frame();
        frames.push((drawn(frame, lasting), drawn(frame, leaving)));
    }
    frames
}

// Generic motion checks follow the drawn cards. They cannot see which
// resting poses the scenery uses while the spell flies and resolves.
#[test]
fn a_spell_on_the_stack_leaves_only_the_two_lands_on_the_table() {
    let mut page = cast_and_resolved("Time Warp");
    let mut on_stack = false;
    for _ in 0..100 {
        page.step(Duration::from_millis(20));
        let frame = page.frame();
        if drawn(frame, Vfx::PrismaticAura) > 0 {
            on_stack = true;
            assert_eq!(frame.table_cards.len(), 2);
        }
    }
    assert!(on_stack);
}

#[test]
fn a_mythic_spell_wears_its_aura_on_the_stack_and_bursts_as_it_leaves() {
    // Time Warp's printing in the card store is a mythic rare.
    let frames = played(&mut cast_and_resolved("Time Warp"));
    let aura = frames.iter().position(|&(aura, _)| aura > 0);
    let burst = frames.iter().position(|&(_, burst)| burst > 0);
    let (Some(aura), Some(burst)) = (aura, burst) else {
        panic!("the aura and the burst are drawn: {frames:?}");
    };
    assert!(aura < burst, "the aura comes before the burst");
    // The aura lasts from the cast until the spell leaves, through its wait on the stack, though
    // the record the spell is drawn with already says the graveyard.
    assert!(
        frames[aura..burst].iter().all(|&(aura, _)| aura == 1),
        "the aura stays on while the spell is on the stack: {frames:?}"
    );
    assert!(
        burst - aura > 20,
        "the spell waits on the stack: {aura}..{burst}"
    );
    assert!(
        frames[burst..].iter().all(|&(aura, _)| aura == 0),
        "the aura goes as the burst begins"
    );
    let bursting = frames[burst..].iter().filter(|&&(_, b)| b > 0).count();
    // The burst rides on the departing card, so it ends with the 350 ms step that takes the
    // card away if that is sooner than its own 550 ms.
    assert!(
        (25..=56).contains(&bursting),
        "the burst plays once, as the card leaves: {bursting} frames"
    );
}

#[test]
fn a_spell_of_another_rarity_wears_no_aura() {
    // Counterspell's printing in the card store is a rare.
    let frames = played(&mut cast_and_resolved("Counterspell"));
    assert!(frames.iter().all(|&(aura, burst)| aura == 0 && burst == 0));
}

#[test]
fn the_baseline_tier_draws_no_procedural_aura() {
    let mut page = cast_and_resolved("Time Warp").with_tier(Tier::Baseline);
    let frames = played(&mut page);
    assert!(frames.iter().all(|&(aura, burst)| aura == 0 && burst == 0));
    assert!(page.frame().draws.iter().all(|draw| !Draw::is_vfx(draw)));
}

#[test]
fn a_spell_with_a_waterbend_cost_is_ringed_with_water_and_leaves_a_wave() {
    // Counterspell has no aura of its own to tell from the water.
    let water = |taps_to_pay| {
        let mut page = cast_for("Counterspell", taps_to_pay);
        played_with(&mut page, Vfx::WaterRing, Vfx::WaterWave)
    };
    let frames = water(Some(true));
    let ring = frames.iter().position(|&(ring, _)| ring > 0);
    let wave = frames.iter().position(|&(_, wave)| wave > 0);
    let (Some(ring), Some(wave)) = (ring, wave) else {
        panic!("the ring and the wave are drawn: {frames:?}");
    };
    assert!(
        frames[ring..wave].iter().all(|&(ring, _)| ring == 1),
        "the ring stays on while the spell is on the stack: {frames:?}"
    );
    assert!(frames[wave..].iter().all(|&(ring, _)| ring == 0));
    // The wave stays where the spell stood for its own 850 ms, longer than the 350 ms step
    // that takes the card away.
    let waving = frames[wave..].iter().filter(|&&(_, wave)| wave > 0).count();
    assert!((80..=86).contains(&waving), "{waving} frames");
    let mut page = cast_for("Counterspell", Some(true));
    let mut places = Vec::new();
    for _ in 0..400 {
        page.step(Duration::from_millis(10));
        places.extend(
            (page.frame().draws.iter())
                .filter(|draw| draw.is_vfx() && draw.uv[0] == Vfx::WaterWave as u16)
                .map(|draw| [draw.model[3], draw.model[7], draw.model[11]]),
        );
    }
    let still = (places.iter())
        .all(|at| (at.iter().zip(&places[0])).all(|(at, first)| (at - first).abs() < 0.01));
    assert!(still, "the wave keeps to where the spell stood: {places:?}");
    assert!(water(None).iter().all(|&drawn| drawn == (0, 0)));
}
