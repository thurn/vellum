-- The base on which a ticket's last landing gate could not build a product. The ticket's next
-- landing moves off that base, when the tip is newer, before it builds anything.
CREATE TABLE land_broken_bases (
    ticket TEXT PRIMARY KEY,
    base TEXT NOT NULL
);
