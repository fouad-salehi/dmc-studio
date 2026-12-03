# DMC Studio Book

This folder holds the concepts guide for the project. It is built with [mdBook](https://rust-lang.github.io/mdBook/).

## Run

```bash
cargo install mdbook
mdbook serve book --open
```

The generated site goes to `target/book`, so no extra `.gitignore` entry is needed.

## Maintenance rule

Every feature or concept added to the app gets a chapter in this book.

1. Copy `CHAPTER_TEMPLATE.md` into the matching folder under `src/`.
2. Add the chapter to `src/SUMMARY.md`. Chapters not written yet stay as drafts: `[Title]()`.
3. Write the chapter and replace the empty link with the file path.

## Folders

- `src/getting-started/` installation and first steps
- `src/interface/` panels, tools and undo
- `src/concepts/` core concepts that do not depend on a tool
- `src/physics/` the physics system
- `src/reference/` shortcuts and glossary
