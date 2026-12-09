# Case contract

## Scope

This starter reads one synthetic Procore requisition with one work-completed line and a separate pending variation marker. It calculates work completed less the retention retained this period, before tax. The variation is visible but excluded from this payment calculation.

## Input and documented fields

The CSVs flatten selected fields from Procore Requisitions (Subcontractor Invoices) responses:

- requisitions.csv: id, project_id, commitment_id, status, and total_claimed_amount.
- requisition_items.csv: id, work_completed_this_period, and work_completed_retainage_retained_this_period.
- The sample requisition status is under_review. Work is R80,000.00; this period's retained amount is R5,000.00; the indicated amount before tax is R75,000.00.

## Illustrative fields

pending_variations.csv is entirely local teaching data. Its illustrativeVariationId, illustrativeStatus, and illustrativeAmountRand columns are not Procore API property names. The CLI prints the pending R12,000.00 variation as visible and excluded. It does not claim that this synthetic row came from a Procore response or that pending changes are always billable.

All monetary values and identifiers in this lab are synthetic and use ZAR for the exercise.

## Offline fixture shape

These are compact, flat CSV projections, not raw Procore JSON response bodies. The standard-library reader accepts unquoted values only. This single-case calculator does not calculate tax, released retainage, materials stored, prior applications, or approved change orders. It does not call Procore or mutate project records.

## Acceptance contract

- Running cargo run --offline --locked reads the checked-in fixtures and prints expected/output.txt.
- Running cargo test --offline --locked exercises that same fixture-loading path and asserts the exact output.
- The gross work must equal the requisition total_claimed_amount for this teaching case.
- Retained amount cannot exceed work completed.
- A pending variation is shown separately and is never added to the payable amount.
- The payable result is expressly before tax.

## Offline adapter contract

Use GET `/rest/v1.0/requisitions?project_id={project_id}` to read the list and GET `/rest/v1.0/requisitions/{requisition_id}/detail?project_id={project_id}` to get the detail. Capture the company and project context, the requisition and commitment IDs, and the billing period or interval with each response. Keep a manifest of downloaded list pages and their response pagination metadata. Resolve each detail response by requisition ID.

For the starter, project the work and retainage for the current period into the supplied CSV shape. Maintain the commitment line ID for the next run, so the same line can be checked against its previous certificate. Incomplete details, unreviewed change orders and currency mismatches should be visible as distinct review items. A provider failure must leave the existing certificate evidence intact.

## Official references

- Procore list requisitions and show/detail operations: https://developers.procore.com/reference/rest/requisitions-subcontractor-invoices
- Procore working with Subcontractor Invoices: https://developers.procore.com/documentation/content/tutorial-requisitions
