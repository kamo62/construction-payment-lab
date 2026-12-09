# 11-hour build roadmap

The starter is a runnable offline payment-calculation slice. These bounded items add payment variations, source integration, and browser review.

1. **Payment engine variations — 3 hours.** Add prior applications, retainage releases, stored materials, approved change orders, tax, and amount/unit accounting.
   - Acceptance: separate fixtures verify each component and the before-tax/after-tax totals against hand-checked arithmetic; pending variation value never enters a payable total.
2. **Procore API adapter — 4 hours.** Add read-only requisition list and detail clients, extended/items views, pagination, and project/company context.
   - Acceptance: synthetic list and detail responses map independently; a list row links to the correct detail; incomplete or unauthorized responses fail clearly; tests run offline.
3. **Browser payment review — 2 hours.** Show gross work, retention, tax status, pending variations, and source line items in an operator view.
   - Acceptance: a reviewer sees R75,000.00 before tax, can expand source fields, and sees the R12,000 variation excluded.
4. **Domain regression checks — 2 hours.** Add invalid-data and rounding cases.
   - Acceptance: negative payable, missing retention, and mixed currency inputs are rejected with a clear message; locked offline tests cover the contract.

Total planned build work: 11 hours. This roadmap is separate from the working CLI case.
