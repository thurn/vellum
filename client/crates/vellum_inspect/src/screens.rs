//! Names kept for the screen tools and their reference data.

/// Legacy recording names and their feature stories.
pub(crate) const ALIASES: [(&str, &str); 6] = [
    ("screen/start", "story/app_screens/start"),
    ("screen/gallery", "story/app_screens/gallery"),
    ("screen/testing", "story/app_screens/testing"),
    (
        "screen/settings",
        "story/app_screens/amethyst-settings-desktop",
    ),
    ("screen/bug-report", "story/app_screens/bug-report"),
    ("screen/analytics", "story/app_screens/analytics"),
];
