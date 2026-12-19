# Claim validator

A single-file Rust program (standard library only, no Cargo
project) that checks a small set of measured reference documents
against a TSV ledger. It was built to keep written claims honest
after the fact: when a document reports numbers and sentences
that were measured somewhere else, the validator re-reads the
document and refuses it unless everything it says is accounted
for in the ledger, in its exact context, against the original
record.

Published by 1OF1 Research. MIT licence — see `LICENSE`.

## Build and run

One rustc invocation (edition 2021) builds the whole tool:

```
rustc --edition 2021 claim-validator.rs -o claim-validator
```

Commands:

```
claim-validator check <refs> <ledger> <source-root>
claim-validator self-test <refs> <ledger> <source-root> <work>
claim-validator counts <refs>
claim-validator contexts <refs>
```

`check` prints `PASS` with the row counts, or `REFUSED` with one
line per failure, and exits 0 or 3 (2 for a usage error).
`self-test` copies the references into `<work>`, confirms the
clean set passes twice with byte-identical output, then plants
five mutations — a stale number, an over-scoped sentence, an
invented traction figure, two swapped numbers, and a dropped
partial-result limit — and confirms each one is refused.
`counts` and `contexts` print the ledger rows a document set
would generate; they are a starting point for a ledger, not a
proof (see the limits below).

In this version the three reference documents are read at fixed
paths under `<refs>`: `census-cost-follows-entries.md`,
`five-readings-that-lie.md`, and
`homelab-2026-12-12/homelab-readings-reference.md`. The bundled
sample uses exactly that layout.

## Try the sample

`sample/` holds a complete worked example, written for this
package: three small reference documents, the original record
they were written from (`sample/sources/sample-record.txt`), and
a ledger generated from them (`sample/ledger.tsv`). Run:

```
./run-sample.sh
```

It builds the validator in a temporary directory, runs the full
check against the sample, and then runs the self-test against
the sample. Both pass. `TEST-RESULTS.txt` records the staging
run's exact outputs, and `tests/` holds the hostile harness
family — small planted-fixture suites that feed the validator
layouts designed to slip past it; each script's header names
the limit it plants.

One disclosure about the sample: the built-in self-test was
written against a specific reference set, and the exact strings
it searches for are compiled into `claim-validator.rs`, where
any reader can see them. The sample documents were written
fresh for this package and deliberately keep those few exact
lines — a licence line, one table row, and one caveat sentence —
so the self-test can run against the sample unchanged.
Everything else in the sample is its own worked example, and
the sample ledger was generated from the sample documents, not
copied from any working ledger.

## What the validator checks

A reference set passes only when all of the following hold:

- Every numeric token in every document has a ledger `TOKEN`
  row, and a `COUNT` row whose count matches how often the
  token stands in the document.
- Every `TOKEN` and `CLAIM` row names a source under the source
  root, and its needle still stands in that source. A source
  path that escapes the root is refused.
- Every `CLAIM` row's text still stands in its document, in
  exact context, and not negated where it stands.
- The ledger's `CONTEXT` and `NAME` rows match the document's
  context units and joined names, with their counts.
- `ORDER` rows pin the sequence of numeric context units;
  `HEADING` rows pin the heading sequence, each heading with
  the number of units before it.
- `PROSE` rows pin the prose units of measured blocks (blocks
  that carry numbers) as a multiset; `PROSEORDER` rows pin
  their sequence whole; `PROSEPOS` rows pin each pinned-prose
  occurrence's anchor — the number of numeric units before it
  in its block. A pinned sentence that is swapped, dropped,
  added, reordered, or moved across a numeric unit is refused.
- `FORBID` rows refuse the phrases they name, under the error
  code their scope names (over-scoped claims and invented
  traction figures, in the sample's ledger).
- The ledger itself is well-formed: seven fields per row, no
  duplicate rows, no empty values, real calendar timestamps in
  the accepted shapes, and a source on every row kind that
  requires one.

Unknown numbers are refused, never read as harmless.

## What it does not check — the bounded claims

The validator's refusals are exact, and so are its limits. It
does not claim any of the following:

- Prose in number-free blocks stays fully free by design. A
  block that carries no numbers is not measured, and reordering
  or moving prose there is invisible to the validator.
- Units with no letter — a bare rule or marker line — are not
  pinned. A pinned unit that crosses such a unit inside a
  measured block changes no anchor and passes; those units are
  anchor-neutral by construction.
- A pinned unit moved between two blocks that carry the
  identical numeric-token signature, the identical local
  structure, and the same anchor is indistinguishable from the
  unit standing where it was. The surviving form of this limit
  is narrow, and it stands.
- Swapping two occurrences of the identical pinned unit that
  stand at the same anchor is a no-op in every pinned sequence
  and is undetectable in principle. At different anchors, the
  swap refuses.
- Negation is checked where a ledgered context unit stands.
  Hypothetical or unlisted negation elsewhere in ledgered
  wording is not pinned.
- Homoglyph forms of ledgered wording are not pinned.
- The heading check reads a subset of setext heading forms;
  setext edge forms outside that subset are not pinned.
- A needle that spans a blank line is not matched as one unit.
- `FORBID` rows refuse only the phrases they name.
- The validator checks a ledger against the documents; it does
  not re-derive the ledger from the sources. Rows produced by
  `counts` and `contexts` are generated from the documents
  themselves, so a generated ledger blesses the document it was
  generated from. A ledger earns its weight from being written
  against the original record, as the sample's `TOKEN` and
  `CLAIM` rows are — not from being generated.
