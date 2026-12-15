use super::{COMMANDS, file_name, run};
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
        "676,375,248,45",
    ];
    let output = run(&args.map(str::to_owned));
    assert_eq!(output.code, 0, "{}", output.stderr);
    let (path, _) = output
        .stdout
        .lines()
        .find_map(|line| line.strip_prefix("wrote ")?.rsplit_once(" ("))
        .expect("the command names the PNG it wrote");
    let label = image::open(path)
        .expect("the middle of Single Player")
        .into_rgb8();
    std::fs::remove_file(path).expect("remove the test picture");
    let ink = label
        .pixels()
        .filter(|pixel| pixel.0.into_iter().all(|value| value > 210))
        .count();
    assert!(ink > 100, "the Japanese label drew {ink} pale pixels");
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
