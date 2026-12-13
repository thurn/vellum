CREATE TABLE native_coverage (
    family TEXT NOT NULL,
    platform TEXT NOT NULL,
    active INTEGER NOT NULL,
    snapshot TEXT NOT NULL,
    PRIMARY KEY (family, platform)
);
