use super::{COMMANDS, crop_of, cut, file_name, open, run, seek_and_act};
use vellum_inspect::cli::Options;

// The layout checks use stub glyphs, so render the PNG to catch missing script
// glyphs. Invoke the command directly because child processes stalled in the
// macOS loader under load, before they could render a frame.
#[test]
fn the_menu_picture_draws_the_replay_font() {
    let args = [
        "png",
        "story/app_screens/amethyst",
        "--locale",
        "japanese",
        "--size",
        "1600x900",
        "--font-scale",
        "150",
        "--region",
        "640,602,320,46",
    ];
    let output = run(&args.map(str::to_owned));
    assert_eq!(output.code, 0, "{}", output.stderr);
    let (path, _) = output
        .stdout
        .lines()
        .find_map(|line| line.strip_prefix("wrote ")?.rsplit_once(" ("))
        .expect("the command names the PNG it wrote");
    let label = image::open(path)
        .expect("the third menu button")
        .into_rgb8();
    std::fs::remove_file(path).expect("remove the test picture");
    let ink = label
        .pixels()
        .filter(|pixel| pixel.0.into_iter().all(|value| value > 210))
        .count();
    assert!(ink > 100, "the Japanese label drew {ink} pale pixels");
}

#[test]
fn the_card_language_picker_draws_japanese_in_its_native_script() {
    let png = COMMANDS
        .iter()
        .find(|command| command.name == "png")
        .expect("the PNG command");
    let args = [
        "story/app_screens/amethyst-language-list-desktop",
        "--size",
        "1440x900",
        "--do",
        "still",
        "--do",
        "press button \"Settings\"",
        "--do",
        "still",
        "--do",
        "wheel region \"menu body\" 0,-1250",
        "--do",
        "still",
        "--do",
        "still",
        "--do",
        "press button \"Card Language\"",
        "--do",
        "still",
    ]
    .map(str::to_owned);
    let options = Options::parse(png.name, &args, png.spec).expect("the options parse");
    let mut head = open(&options).unwrap_or_else(|_| panic!("open the story"));
    seek_and_act(&mut head, &options, &options.at).expect("open the Card Language list");
    let frame = head.frame();
    assert!(
        frame.undrawn.is_empty(),
        "the Card Language list has all of its glyphs: {:?}",
        frame.undrawn
    );
    let region = crop_of(&mut head, "menuitem \"日本語\"", 1.0).expect("the Japanese menu item");
    let pixels = head.pixels();
    let (width, _) = head.size();
    let row = cut(&pixels, width, region);
    let ink = row
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[..3].iter().all(|&value| value > 180))
        .count();
    assert!(
        ink > 50,
        "the Japanese menu item drew {ink} pale pixels in {region:?}"
    );
}

#[test]
fn png_do_holds_the_frame_under_the_bug_report_overlay() {
    let png = COMMANDS
        .iter()
        .find(|command| command.name == "png")
        .expect("the PNG command");
    let args = [
        "verbs-zones",
        "--at",
        "start",
        "--size",
        "1600x900",
        "--do",
        "key Cmd+B",
        "--do",
        "still",
        "--do",
        "press 800,450",
        "--do",
        "still",
    ]
    .map(str::to_owned);
    let options = Options::parse(png.name, &args, png.spec).expect("the options parse");
    let mut head = open(&options).unwrap_or_else(|_| panic!("open the recording"));
    seek_and_act(&mut head, &options, &options.at).expect("seek and open the bug report");
    let frame = head.frame();
    assert!(
        frame.over_under(),
        "the bug report frame draws only its overlay"
    );
    let under = frame
        .under
        .as_deref()
        .expect("png --do settles assets before acting so Frame::under is held");
    assert!(
        under.undrawn.is_empty() && !under.draws.is_empty(),
        "the held frame beneath the report is complete"
    );
    assert!(
        frame.undrawn.is_empty(),
        "the bug report overlay has all of its glyphs and icons"
    );
    let pixels = head.pixels();
    let (width, height) = head.size();
    assert_eq!(pixels.len(), (width * height * 4) as usize);
    let (chunks, _) = pixels.as_chunks::<4>();
    let first = chunks[0];
    assert!(
        chunks.iter().any(|&pixel| pixel != first),
        "render_over_under painted the overlay over the held frame"
    );
}

#[test]
fn two_processes_drawing_the_same_moment_get_distinct_names() {
    let png = COMMANDS
        .iter()
        .find(|command| command.name == "png")
        .expect("the PNG command");
    let args = ["verbs-zones", "--at", "1500ms"].map(str::to_owned);
    let options = Options::parse(png.name, &args, png.spec).expect("the options parse");
    let moment = options.at.to_string();
    assert_ne!(
        file_name(&options, &moment, 123),
        file_name(&options, &moment, 456),
    );
}
