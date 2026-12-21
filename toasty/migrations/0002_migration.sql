PRAGMA foreign_keys = OFF;
-- #[toasty::breakpoint]
CREATE TABLE "_toasty_new_torrents" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "torrent_id" TEXT NOT NULL,
    "torrent_file" BLOB,
    "magnet_link" TEXT NOT NULL,
    "name" TEXT NOT NULL,
    "content_folder_id" INTEGER NOT NULL,
    "status" TEXT NOT NULL CHECK ("status" IN ('resolving', 'pending_validation', 'downloading', 'imported')),
    "size" INTEGER,
    "missing_in_backend" BOOLEAN NOT NULL
);
-- #[toasty::breakpoint]
INSERT INTO "_toasty_new_torrents" ("id", "torrent_id", "torrent_file", "magnet_link", "name", "content_folder_id", "status", "size") SELECT "id", "torrent_id", "torrent_file", "magnet_link", "name", "content_folder_id", "status", "size" FROM "torrents";
-- #[toasty::breakpoint]
DROP TABLE "torrents";
-- #[toasty::breakpoint]
ALTER TABLE "_toasty_new_torrents" RENAME TO "torrents";
-- #[toasty::breakpoint]
PRAGMA foreign_keys = ON;
