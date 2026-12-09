# Construction Payment Lab

A small offline Rust CLI that calculates one Procore-style requisition line: R80,000.00 of work less R5,000.00 retained this period gives R75,000.00 before tax. A separate pending variation remains visible and is excluded from that payable amount.

## Run

From this directory:

    cargo run --offline --locked
    cargo test --offline --locked

The CLI reads the checked-in files under fixtures/. It makes no network calls and uses only the Rust standard library. The fixture reader intentionally supports a small unquoted CSV subset.

## Case and contract

- Contract and field boundaries: docs/contract.md
- Build roadmap: docs/roadmap.md
- Fixtures: fixtures/requisitions.csv, fixtures/requisition_items.csv, and fixtures/pending_variations.csv
- Exact output: expected/output.txt

The pending variation is displayed for review but does not affect the requisition calculation. Tax is intentionally outside this starter calculation.

## Official API references

- [Procore Requisitions and Subcontractor Invoices API](https://developers.procore.com/reference/rest/requisitions-subcontractor-invoices)
- [Procore guide to Subcontractor Invoices](https://developers.procore.com/documentation/content/tutorial-requisitions)
