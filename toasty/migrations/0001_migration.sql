CREATE TABLE "torrent_content_files" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "selected" BOOLEAN NOT NULL,
    "source" JSON NOT NULL,
    "dest" JSON,
    "torrent_id" INTEGER NOT NULL
);
-- #[toasty::breakpoint]
CREATE INDEX "index_torrent_content_files_by_torrent_id" ON "torrent_content_files" ("torrent_id");
