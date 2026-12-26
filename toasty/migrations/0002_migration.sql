CREATE TABLE "content_files" (
    "id" INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    "name" TEXT NOT NULL,
    "content_folder_id" INTEGER NOT NULL
);
-- #[toasty::breakpoint]
CREATE INDEX "index_content_files_by_content_folder_id" ON "content_files" ("content_folder_id");
