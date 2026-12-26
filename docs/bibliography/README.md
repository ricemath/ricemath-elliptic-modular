# Source register

Every public function shows its sources and its method. The register is data; `tools/bibliography.py` checks it and makes the generated files.

Files:
- `works.toml`: one table per work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or "no". A check of the data does not prove that the work was read.
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived (this repository derives it), definition, algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt`: the names at the start; it only gets shorter.

A function is complete when it is definition or derived (with the definition or a full derivation in its section), or has one ref with a locator and `read` direct or via, or is same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: "none"` and `locator: "missing"`.

Sources rule (owner decision of 2026-12-25): only public academic papers, government publications and open source works with a licence that fits MIT OR Apache-2.0. No paid standard. A free paper gives the formula, not the right to copy its text, tables or figures.

Commands:
- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and the README line.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, when the register and the code differ. The gate runs it.
