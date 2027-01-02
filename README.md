<div align="center">

# Payer Drift

**Learns how each payer normally pays you from past 835 remittances, then tells you the moment that changes.**

*"Meridian Mutual began denying 97110 with CO-97 on March 3, 2026."*

**[Live demo](https://proman2212.github.io/payer-drift/)** · [Denial worklist](#the-denial-worklist) · [Denial rules](#denial-rules) · [Claim check](#claim-check) · [Underpayments](#underpayments) · [Claims sent](#claims-sent) · [Analytics](#analytics) · [Use your own data](#use-your-own-data) · [CSV template](examples/template.csv)

[![CI](https://github.com/proman2212/payer-drift/actions/workflows/ci.yml/badge.svg)](https://github.com/proman2212/payer-drift/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e)
![License: MIT](https://img.shields.io/badge/license-MIT-3b82f6)

<img src="docs/overview-dark.webp" alt="Payer Drift overview: four payers changed how they pay you, with revenue at risk, KPIs and a drift timeline" width="100%">

</div>

---

Payers change their rules without telling you. A bundling edit, a new prior-auth list, a fee schedule update, a claims system migration. You find out weeks later, when the A/R report looks wrong.

Payer Drift reads the 835 ERA files you already receive (or a CSV export from your billing system), learns each payer's normal behavior (denial patterns per procedure and reason code, allowed amounts, days to pay, payment rhythm) and flags the date that behavior broke. Each alert is a plain sentence, the evidence behind it, the money involved and what to do next.

It also turns every denial into work: a worklist that says why each claim was denied, which team usually fixes it, what it is likely worth, when the appeal window closes, and, once a later remittance arrives, whether the payer paid it.

And it works out why each payer denies: *"Northwind Health denies 97110 with CO-151 when billed at 4 or more units"*, with the evidence, what the paid claims did differently and the fix.

Then it checks the claims you're about to send against all of that, before they go out: which lines will be denied, why, how much payment that puts at risk, and the change that clears them.

Once they're sent, it reads the 999 and 277CA acknowledgments that come back, matches every claim (your 837s) with the remittance that answers it, and finds what no remittance shows: the batch the clearinghouse rejected, the claim a payer rejected that nobody sent again, the batch a payer never received, the claim that's past the payer's usual time, the line left off a decision, the code paid as a cheaper one. And an analytics page shows how the practice gets paid, month by month and payer by payer.

It's a single Rust binary with the dashboard built in. It runs on your machine, needs no database and sends no data anywhere. The same engine is also compiled to WebAssembly, so the [live demo](https://proman2212.github.io/payer-drift/) can read your own files inside the browser tab without uploading them.

## What it finds

From the included synthetic demo practice (fictional payers, generated data):

| | Alert | Impact |
|---|---|---|
| 🔴 | **Cobalt Life & Health** began denying **73721** with **CO-197** on October 7, 2026 | $3,323 / month |
| 🔴 | **Meridian Mutual** began denying **97110** with **CO-97** on March 3, 2026 | $2,436 / month |
| 🔴 | **Summit Shield** was denying claims with **CO-16** from September 15 until October 27, 2026 | $5,814 lost, resolved |
| 🟠 | **Northwind Health** began paying **20 days slower** on October 28, 2026 | $16.6K held in A/R |
| 🟡 | **Aurora Health Partners** cut the allowed amount for **99214** by **11.5%** on July 1, 2026 | $509 / month |
| 🟢 | **Tidewater Medicaid Plan** stopped denying **97530** with **CO-151** on July 10, 2026 | $124 / month recovered |

All six planted changes are found close to their true dates, with no false alarms, across every seed in the test suite.

<table>
<tr>
<td width="62%"><img src="docs/drift-light.webp" alt="Drift detail in light mode: headline, learned normal vs since onset, weekly chart with onset marker, why this matters, what to do, evidence claims"></td>
<td width="38%"><img src="docs/mobile-dark.webp" alt="Payer Drift on a phone, dark mode"></td>
</tr>
</table>

Every alert explains itself:

- **The learned normal against what's happening now**, with line counts and date ranges, so you can see how much history it rests on.
- **A weekly chart** with the onset marked, the learned levels drawn as reference lines and a table view of the same data.
- **Why it happened**, worked out from the claims: *"96.3% of affected lines were billed on the same claim as 97140"*, *"Other payers applied CO-97 to 97110 on 1.6% of lines over the same period, so this is specific to Meridian Mutual"*, *"Remark M15 appears on 100% of affected lines"*.
- **What to do**: a playbook for that reason code (bundling, prior auth, medical necessity, timely filing, fee cuts, slowdowns).
- **Evidence**: the most recent affected claims with payer claim numbers, ready to export as CSV for your billing team.
- **How it was detected**: the test, the log-likelihood ratio and a multiple-comparison-corrected p-value.

<img src="docs/payers-dark.webp" alt="Payers page: every payer's learned fingerprint with denial rate, days to pay, paid to billed, payment rhythm and a stability score" width="100%">

## The denial worklist

<img src="docs/worklist-dark.webp" alt="Denial worklist: claims to work, expected recovery, recovered amount and how often resubmissions were paid, with denied amounts broken down by cause" width="100%">

Every denied or partly denied claim in your remittances, ready to work:

- **Why, and who fixes it.** Each reason code is sorted into a cause (authorization, eligibility, coordination of benefits, coding and bundling, missing information, medical necessity, not covered, benefit limit, timely filing, duplicate, provider enrollment) with the team that usually owns it and the next step. Reason and remark codes are spelled out on every line, along with the other services billed on the same claim.
- **What it's worth.** A likely-recovery rate per denial, learned from how often that payer paid the same kind of denial once it was worked, blended with a default for the cause. Denied amount times that rate gives the expected recovery, and the list is sorted by it.
- **When it's due.** A deadline from the remittance date and the payer's appeal window (90 days by default; set each payer's own under *Appeal windows*). Priority rises as the deadline gets close: Urgent, High, Normal, Low.
- **Outcomes without data entry.** When a later 835 decides the same claim again, the denial is marked *Paid later*, *Partly paid* or *Denied again* (with a link to the new denial), and the recovered amount is counted. Duplicates of a claim that was already paid are closed as *Original was paid*.
- **Linked to payer changes and rules.** Denials caused by a detected drift link to it, and each drift shows how many of its claims are still open. Denials that match a [denial rule](#denial-rules) are marked *Rule* and show the pattern and the fix for next time.
- **Work it as a team.** Status, assignee and a notes log on each denial; select several to set status or assignee at once; views for *To work*, *Due in 14 days*, *Waiting on payer*, *Past deadline* and *Resolved*; filters by payer, cause, team and assignee; and search across claim numbers, codes and notes.
- **Paperwork.** *Copy appeal letter* (or a cover letter for a corrected claim) fills in the claim, services, codes and amounts and leaves patient details as bracketed blanks. *Export CSV* gives the filtered list with deadlines, estimates, status and the last note.

<img src="docs/worklist-light.webp" alt="One denial opened: priority, status and cause; amount denied, likely recovery and days left to appeal; link to the payer change it belongs to; the denied line with its reason and remark codes; what to do next" width="100%">

Where your work is saved depends on how you run it. With your own files on your computer, it goes to `payer-drift-worklist.json` in the folder you start from (or `--worklist FILE`). In the live demo, and for the demo practice, it stays in your browser's local storage. The worklist is matched to denials by payer, claim number and remittance date, so it carries over when you load the same files again with new ones added.

## Denial rules

<img src="docs/rules-dark.webp" alt="Denial rules page: why payers deny, with rules found, the share of denied dollars they explain, payments at stake per month and matching denials to work, then a rule card for Meridian Mutual with its conditions, denial rates against comparison groups, and the fix" width="100%">

Drifts tell you when a payer changed. Rules tell you what the payer does now, every time, so you can bill around it. For each payer and denial reason, Payer Drift searches the billing details on every line it decided: the procedure code or family (office visits, therapy), other codes on the same claim, modifiers present or missing, units, and days from service to decision. It keeps the few combinations that explain the denials and writes each one as a sentence:

| Rule found in the demo | Denied | Elsewhere | Fix the paid claims show |
|---|---|---|---|
| Since March 3, 2026, **Meridian Mutual** denies **97110** with **CO-97** when billed with **97140** without modifier 59 | 44% | 1.1% of its other lines | With modifier 59 or an X modifier: 10% |
| Since October 7, 2026, **Cobalt Life & Health** denies **73721** with **CO-197** | 69% | none | Get prior authorization |
| **Northwind Health** denies **97110** with **CO-151** at 4 or more units | 80% | none | At 3 or fewer units: 0 of 1,601 denied |
| **Aurora Health Partners** denies office visits with **CO-97** when billed with **20610** without modifier 25 | 90% | 0.8% | With modifier 25: 0 of 158 denied |
| **Tidewater Medicaid Plan** denies **J3301** with **CO-96** | 86% | none | Not covered: tell the patient first |

Each rule card shows:

- **The evidence**: how often lines billed this way are denied, against the payer's other lines for the same code, the same lines at other payers, and the version that gets paid (with the modifier, at fewer units, filed sooner).
- **The fix**, worded for the pattern: add modifier 59 or 25 when the service was separate, bill within the payer's unit limit, get the authorization, warn the patient about a non-covered item.
- **What it costs**: what the denied lines would have paid at the payer's usual rate, per month, the billed charges denied, and whether the payer still does it (the last 90 days).
- **Links** to the matching denials in the worklist (*Work 76 denials*), to the drift that started it, and to the claims behind it, with the method spelled out.

*Copy billing checklist* gives your billing team the rules grouped by payer, ready to paste into a front-desk or coding checklist; *Export CSV* gives the same as a table. Each payer's profile lists its rules too.

<img src="docs/rules-light.webp" alt="One rule opened in light mode: Aurora Health Partners denies office visits with CO-97 when billed with 20610 without modifier 25, 89% denied against 0% with modifier 25, the fix, the method and the six most recent claims" width="100%">

## Claim check

<img src="docs/check-dark.webp" alt="Check claims page: drop an 837 or a claims CSV, or type one claim and get a live verdict. Here Northwind Health 97110 at 4 units is likely denied with CO-151, 78% of lines like it denied, with the fix" width="100%">

Rules and drifts describe the past. The claim check uses them on the claims you haven't sent yet. Drop an **837P or 837I** from your billing system (or a CSV of claims, one row per service line), and every line is checked against what that payer's remittances taught:

| Finding | When | Verdict |
|---|---|---|
| **Payer rule** | The line matches a mined rule: the code, the claim's other codes, modifiers present or missing, units | *Likely denied* when the rule denies at least half such lines, otherwise *At risk* |
| **Recent change** | An active denial drift on that code (or payer-wide) not already explained by a rule | *Likely denied* or *At risk*, by the denial rate since the change |
| **Already paid** | The payer already paid this claim number, and it is sent again as an original | *Likely denied* as a duplicate (CO-18): don't resend |
| **Denied before** | The payer denied this claim number before; links to the denial in the worklist | Send the correction as a replacement (frequency 7) with the payer's claim number |
| **Rejected before** | The batch's 999 or the claim's 277CA rejected it, and it hasn't been sent since | Sent as a correction (frequency 7 or 8): *Likely denied*, since a rejected claim was never on file to correct, so send it as a new claim. Sent as a new claim: *Review*, with what to correct first |
| **Still being decided** | The payer's 277CA accepted the claim and no remittance has decided it, and it is sent again as an original | *Likely denied* as a duplicate (CO-18): don't resend, and ask for its status once it's overdue. *At risk* when it was sent and isn't answered yet, still on time |
| **Never acknowledged** | Overdue, and the payer never acknowledged it on a 277CA | Sending it again is right: shown, not counted. A correction is *At risk*: the payer may have nothing to correct |
| **Payer claim number** | A correction without the payer's claim number (from its 277CA or remittance), or with another one | *At risk* when missing, *Likely denied* when it doesn't match |
| **Filing limit** | The line's date of service is past the payer's filing limit (90 days by default, each payer's own under *Filing limits*), or within 14 days of it. Not for a correction of a claim already on file | Past it: *Likely denied* with CO-29, with proof of timely filing when its first submission went out in time. Close: *Review*, send today |
| **Never billed** | A code the payer has never paid you for, or units above the most it has ever paid | *Review* |
| **Unknown payer** | No remittances from that payer yet | *Review* |
| **Good to know** | A fee cut or slower payment that won't deny the claim but changes what to expect | Shown, not counted |

Each claim gets a verdict and an estimate of the payment at risk: the contracted rate for each code when a fee schedule is loaded (otherwise the payer's recent allowed amount per unit), times the units, times the rule's denial rate. The demo's next batch, 29 claims dated the week after its last remittance, comes back with **9 likely denied, 1 at risk, 4 to review and 15 clear, with $709 of about $4,354 at risk**. Its routine fixes hold back the two duplicates, send the Meridian correction as a new claim and the Cobalt resend as a replacement with the payer's claim number; with the coding fixes and a prior authorization number too, nothing in the batch is left to fix.

Claims already sent are looked up among the claims sent that aren't settled (waiting, overdue or rejected), with what their 999s and 277CAs said, so the batch is checked against the claims still out there too. In the demo batch, a Meridian claim rejected for an invalid member ID comes back as a replacement (*nothing on file to replace: send it as a new claim once the member ID is corrected*), a claim from the batch the 999 rejected is sent again (*right, if the billing provider's NPI is in now*), a claim Tidewater accepted on December 15 and is still deciding is about to go out a second time (*a duplicate: don't resend*), and a claim from Aurora's lost batch is sent again (*never acknowledged: sending it again is right*). Each links to the claim on the Claims sent page, with its way so far. Two September visits found in a backlog test the filing limit: a Summit Shield visit from September 8 is 11 days past it (*likely denied with CO-29*), and a Tidewater visit from September 25 has 6 days left (*send today*). Set a payer's own limit under *Filing limits* on the check page and the batch is checked again.

- **What to fix first** lists each problem once across every claim it touches, worst first, with the fix and the dollars, so one change to a billing template clears several claims.
- **Check one claim** is a form for a single claim: pick the payer, type the codes, modifiers and units, and the verdict updates as you type. Change 97110 ×4 to ×3 for Northwind and it turns *Clear*.
- **Each claim opens** to its lines, with the evidence behind every finding, the fix, and links to the rule, the drift or the earlier denial.
- *Copy fix list* gives the billing team a plain-text list to work through; *Export CSV* gives one row per finding.
- **Fix and export.** Most findings come with the fix, made in the file: add a modifier, bill fewer units, leave a line off, add the prior authorization number, send a correction as a new claim or as a replacement with the payer's claim number, or hold a claim back. Choose them claim by claim, choose a group's fix on every claim it touches under *What to fix first*, or choose every routine fix at once (frequency codes, payer claim numbers, duplicates held back; coding fixes are never chosen for you). *Make the fixes* edits the file, checks the batch again and offers the corrected file to download, with what changed on each claim and an undo. Everything else in the file stays as it came in; an 837's control counts, line numbers, claim totals and loop numbering are kept right.
- In the terminal, `payer-drift check claims.837 --data ./remits` prints the same verdicts, and `--strict` exits with status 1 when any claim is likely denied or at risk, so a billing export can be checked before it is submitted. `--filing-days 180` and `--filing MRDN1=365` set the filing limits, or `--worklist payer-drift-worklist.json` takes the ones saved on the dashboard. `--fixed corrected.837` makes the routine fixes, writes the corrected file and checks it again.

<img src="docs/check-light.webp" alt="Claim check results in light mode after the fixes: 4 of 27 claims left to fix, the corrected batch with 8 changes on 7 claims and 2 held back, each change listed by claim, with undo and a download of demo-claims-corrected.837, then what to fix first with the fix each group can take, and a Cobalt Life and Health claim opened to add its prior authorization number" width="100%">

Only the payer, claim number, frequency code, dates and service lines are read from an 837. Patient and subscriber names, member IDs, addresses and diagnoses are skipped, and nothing is stored: the claims are checked and forgotten. Try it with [`examples/claims-sample.837`](examples/claims-sample.837) (the demo batch) or the claims CSV template, [`examples/claims-template.csv`](examples/claims-template.csv).

## Underpayments

<img src="docs/underpaid-dark.webp" alt="Underpayments page: $11.9K underpaid on 898 claims, $5,394 still inside the appeal window, $1,798 a month still being lost and 87% of paid lines held to the contract, then Meridian Mutual still paying its old rates for five therapy codes, code by code, with the fix" width="100%">

A denial is easy to see. A claim paid $18 short is not. The underpayment check holds every paid line to the amount it should have been allowed, and groups the shortfalls by cause, so one request to the payer recovers every claim it touched:

- **Against your contract.** Add your fee schedule (a CSV of payer, procedure code, modifiers, rate per unit and the dates each rate applies) and each line is held to the contracted rate for its date of service, times the units billed, never more than the charge. Pricing modifiers (26, TC, 50, 52 and so on) take their own rate.
- **Against the payer's usual rate.** For a payer with no fee schedule, the payer's own rate for the code is the benchmark when it's steady: at least 20 lines, 60% of them within 1% of one amount. After a detected fee cut, the rate before it.

A line is short when it's at least $1 and 1% below a contract rate, or 5% below a usual rate. Denials, secondary payments and lines with nothing allowed are left out, and the payer's latest decision on each line is the one compared, so a corrected claim replaces the first payment.

| Cause | What it means | In the demo |
|---|---|---|
| **Old contract rates** | Your contract changed the rates, and the payer still pays the ones before | Meridian Mutual never loaded the 2026 renewal's 5% therapy raise: $3,988 on 626 claims since July 1, 2026 |
| **Units cut** | Allowed for fewer units than billed | Summit Shield pays one unit short on about 1 in 23 multi-unit therapy lines: $3,725 on 91 claims |
| **Wrong rate** | The payer pays a code at one amount, not the contracted rate | Aurora Health Partners pays 99214 at $144.92, not the contracted $163.75: $2,825 on 150 claims since July 1, 2026, linked to the fee cut it detected |
| **Paid as another code** | The remittance shows the payer decided the line as a different code (SVC06) and paid that code's rate | Cobalt Life & Health paid 99214 as 99213 on 31 lines: $1,390 below the contract for 99214 |
| **Reduction** | A multiple-procedure reduction (CARC 59) | |
| **Fee cut** | No contract rate, and the payer's rate fell from its usual amount | Without the fee schedule, Aurora's cut is found this way instead |

The demo practice comes with its fee schedule (`payer-drift demo --contract` writes it out). Tidewater Medicaid Plan has no rates in it, so its lines are held to its usual rate, and it pays as expected. In all, **$11,928 short on 898 claims, $1,798 a month still being lost**, and nothing flagged that wasn't planted.

- **Each pattern** shows what was paid against what was expected, code by code, how much is still inside the appeal window (the worklist's window for that payer), and the run rate while it's still happening.
- **Export for the payer** writes every underpaid line (claim numbers, date of service, units, allowed, expected, the difference and the rate it was held to) as the list to attach to a reprocessing request, and **Copy request letter** writes the request.
- **Underpaid claims** filter by appeal window, payer and pattern, and each opens to its lines with the contract row behind every expected amount.
- **What was compared** shows how many lines were held to the contract, to a usual rate or not compared, the codes your fee schedule misses, rows that match no payer, and lines allowed *above* the contract (a sign the fee schedule is out of date).
- In the terminal, `payer-drift underpaid --data ./remits --contract fees.csv` prints the same, and `--csv FILE` writes every line.

<img src="docs/underpaid-light.webp" alt="Underpaid claims in light mode, filtered to Summit Shield's units pattern: one claim opened to show each line's expected allowed amount, what was allowed and the contract row it was held to" width="100%">

## Claims sent

<img src="docs/claims-dark.webp" alt="Claims sent page: $21.3K rejected on 59 claims not sent again with 99.6% accepted the first time, $11.5K overdue on 25 claims, $259.5K waiting on time, 96.7% of 21,316 claims answered in a median 18 days and 87 lines not paid as sent, then a card for the batch of December 11, 2026 that the clearinghouse's 999 rejected for the billing provider's missing NPI, with its errors and claims" width="100%">

A remittance tells you what a payer decided. It can't tell you what it never decided. Add the 837s you sent (or a claims CSV with the date each was sent), and the 999s and 277CAs that came back for them, and every claim is matched with what was said about it, by payer, claim number and date of service, with corrections joining the claim they replace:

| Finding | What it means | In the demo |
|---|---|---|
| **Batch rejected (999)** | The clearinghouse's 999 rejected a whole batch, so none of its claims reached a payer | Demo Clearinghouse rejected the 55 claims sent on December 11, 2026: the billing provider's NPI (NM108 and NM109 in loop 2010AA) was missing. $20,236, never resent |
| **Rejected (277CA)** | A clearinghouse or payer rejected claims on its 277CA, and nobody sent them again | Meridian Mutual rejected 4 claims for an invalid subscriber member ID (A7:164:IL), $1,075; 16 more it rejected the same way were corrected and sent again |
| **Batch never answered** | Every claim sent on one day or in one batch is past its time, while the payer answers claims sent after it | Aurora Health Partners never answered the 4 claims sent on October 13, 2026: $2,282, with 23 days left to file. The clearinghouse forwarded the batch; Aurora never acknowledged it |
| **No answer** | Claims past the time the payer takes for 95% of its answers, plus a margin | 25 claims overdue across all six payers, $11,525 billed, oldest first |
| **Lines left off** | The payer decided the claim but not every line on it | Tidewater Medicaid Plan answered 56 claims without their last line: $4,482 billed with no decision |
| **Paid as another code** | The remittance names the code billed (SVC06) and pays a different one | Cobalt Life & Health paid 99214 as 99213 on 31 lines, $1,390 less |
| **Slower than usual** | Claims past the time the payer used to take, but inside the time it takes since a detected slowdown | 31 Northwind Health claims, $12,158: nothing to resend yet, but plan the cash for later |

- **Each payer's time to answer** is learned from its own answers in the last year, from a detected slowdown on when there is one, and corrected claims get their own time, never shorter than for originals. The table shows the median, where *overdue* starts, and what's waiting and overdue at each payer.
- **The filing limit** (90 days from the date of service by default, each payer's own under *Filing limits*) is on every claim still waiting, so you know which to resend first and which need proof of timely filing. Claim check holds the claims you're about to send to the same limits.
- **Every claim opens** to its way so far: each time it was sent, the 999 for its batch, each 277CA (forwarded, accepted, rejected, with the status code and the payer's claim number) and each remittance, then its lines: what was paid, denied or left off and the code it was paid as.
- *Copy for a status call* writes the claims with their dates, charges, the payer's claim numbers and the lines in question, ready for a call or a 276 status request, and *Export the list* writes it as a CSV. Paid claims with no claim on file (paper claims, another clearinghouse) are listed too, so nothing is matched by guesswork.
- In the terminal, `payer-drift match --data ./remits --sent ./claims-sent` prints the same, and `--csv FILE` writes the lines of every claim to follow up.

<img src="docs/claims-light.webp" alt="Claims rejected, not sent again: a Meridian Mutual claim opened to its way so far, sent December 4, 2026, batch accepted by the 999, forwarded by the clearinghouse, rejected by Meridian Mutual the next day with A7:164:IL for an invalid subscriber member ID, and not on file with the payer now" width="100%">

### Acknowledgments: 999 and 277CA

A claim can stop before any payer sees it, and a remittance never says so. The acknowledgments do:

- **The 999** answers each 837 batch: accepted, or rejected with the segment, loop and data element at fault (IK3, IK4). It is matched to the batch by its group and set control numbers, so a rejected batch lists every claim in it, with the errors in words: *NM1 segment 7 in loop 2010AA (billing provider): NM108 and NM109 required data elements missing*.
- **The 277CA** answers each claim, first from the clearinghouse (received, forwarded to the payer) and then from the payer (accepted for processing with its claim number, or rejected with a status code). It is matched by claim number, batch, payer and charge. Status codes are written out: *A7:164:IL* is *rejected for invalid information: contract or member number (subscriber)*.
- **Rejections are followed through.** A claim rejected and then sent again is counted as resent, not lost; one rejected and never sent again is listed with the reason, the fix and the filing limit, which keeps running because a rejected claim was never received.
- **Claim check reads them too.** A claim about to be sent again is checked against its acknowledgments: a correction of a claim that was rejected has nothing on file to correct, a second copy of a claim the payer accepted is a duplicate, and a correction needs the claim number from the payer's 277CA. See [Claim check](#claim-check).
- **A missing claim says where it stopped.** The lost Aurora batch reads *Demo Clearinghouse accepted the batch on October 13, 2026 and passed it on, but Aurora Health Partners never acknowledged receiving them*: the trace numbers on the clearinghouse's 277CA are what to ask about. A claim the payer accepted and never decided is on file, and its 277CA is the proof it was sent in time.
- **First-pass acceptance**, claims rejected and resent, and claims a payer accepted that are still waiting are counted on the page and by payer. In the terminal, `payer-drift match --sent ./claims-sent --sent ./acks` prints them with the findings.

In the demo, 21,316 claims were sent over 20 months: 20,617 answered, 615 waiting on time, 25 overdue and 59 rejected and never sent again, 99.6% accepted the first time, with every planted problem found and nothing else, on every seed in the tests. The demo's 837s and acknowledgments come with it (`payer-drift demo --sent` and `payer-drift demo --acks` write them out); only the payer, claim and batch numbers, dates, codes, units, charges and statuses are read from them.

## Analytics

<img src="docs/analytics-light.webp" alt="Analytics page: the last 12 complete months, $1.58M paid on 12,403 claims, 87.6% clean the first time, a 12.4% denial rate, 20 days to pay and $43.4K recovered, each against the months before; payments by month stacked by payer, and denial rate by month per payer with a tooltip for August 2026" width="100%">

The same remittances, as the numbers a practice manager reports on. Pick the last 3, 6 or 12 complete months (a month still in progress isn't counted until it ends) and one payer or all of them:

- **Six figures** against the months before: paid, claims decided, clean the first time (no denial on any line of the first decision), denial rate, median days from service to payment, and recovered (denials paid on a later remittance).
- **Paid by month**, stacked by payer, and **denial rate by month**, a line per payer with all payers dashed. Each payer keeps its color on every chart, whatever is filtered.
- **Why claims are denied**: denied dollars by cause, with the team that usually fixes each, and the reason codes behind them.
- **Days from service to payment** as a distribution with the median marked, and, with claims sent loaded, **claims sent by month** and how long after the service they went out.
- **Payers compared** and **procedure codes**: claims, paid, share, clean and denial rates (with the change in points), days to pay, billed against paid and paid per unit.

Each chart has a table view and a tooltip, and works with the keyboard: arrow keys move through the bars or months.

<img src="docs/analytics-dark.webp" alt="Analytics in dark mode: $309.6K denied on 1,654 lines by cause, coding and bundling first, with the top reason codes; the distribution of days from service to payment with its median of 20 days; and claims sent by month" width="100%">

## Quick start

You need [Rust](https://rustup.rs) 1.87 or newer.

```bash
git clone https://github.com/proman2212/payer-drift.git
```

```bash
cd payer-drift
```

```bash
cargo run --release -- serve --demo
```

Open <http://127.0.0.1:7835>. The demo is a fictional orthopedics and PT practice with six payers, 20 months, 661 remittance files and about 40,700 service lines, including resubmissions and appeals that the payers later paid or denied again, its fee schedule and the 837s it sent. Every alert and rule you see was planted in the generator, so you can check them against the truth in [`src/synth.rs`](src/synth.rs).

## Use your own data

Payer Drift reads five kinds of file, and you can mix them:

| You have | Use |
|---|---|
| **835 / ERA files** from your clearinghouse or payer portals | Any of `.835 .edi .era .x12 .txt .dat`, one file or thousands, nested folders are fine |
| **No 835s**, but your billing system can export payment detail | The **CSV template**: one row per service line ([`examples/template.csv`](examples/template.csv)) |
| **Your fee schedule**, the rates in your payer contracts | The **fee schedule CSV**: one row per payer, code and rate period ([`examples/contract-template.csv`](examples/contract-template.csv)) |
| **The claims you sent**, to find the ones never answered | **837P or 837I** files as you sent them, or the [claims CSV template](examples/claims-template.csv) with a `submitted` column for the date each was sent |
| **What came back for them**, to find the ones rejected | **999** and **277CA** files from your clearinghouse and payers, any of `.999 .277 .ack .x12 .edi .txt` |

Claims you are *about* to send go on the **Check claims** page instead: they're checked, not matched. A file added twice (a folder dropped again, a download saved twice) is read once.

<img src="docs/data-dark.webp" alt="Data page: drop 835s or a CSV, your fee schedule, the 837s you sent and their 999s and 277CAs, or choose a folder; the CSV template, fee schedule and claims sent, each with a template; files are read in the browser and never uploaded" width="100%">

There are three ways to load them:

1. **In the browser, nothing installed.** Open the [live demo](https://proman2212.github.io/payer-drift/), go to **Data & method** and drop your files or a folder. The engine runs inside the tab as WebAssembly: the files are read on your device and never uploaded. Reload the page to clear them.
2. **On your computer.** `cargo run --release -- serve --data ./remits` (a folder of 835s, a CSV, or both), or start with `--demo` and drop files on the Data page. They go only to the local server on `127.0.0.1`.
3. **In a terminal.** `payer-drift scan --data payments.csv` prints the alerts, `payer-drift rules --data payments.csv` the denial rules with their fixes, `payer-drift underpaid --data payments.csv --contract fees.csv` the underpayments, `payer-drift match --data payments.csv --sent ./claims-sent --sent ./acks` the claims rejected or never answered, and `payer-drift check claims.837 --data payments.csv` checks claims before you send them.

Payer Drift needs history to learn from. Around **6 months** of remittances gives a usable baseline; 12 months or more is better. With less, the dashboard shows what it has read and says it is still learning rather than guessing.

### The CSV template

Download it from the Data page, run `payer-drift template`, or copy [`examples/template.csv`](examples/template.csv). The example rows show a paid line, a contractual adjustment, a denial with CO-97 and a denied claim.

| Column | Needed | Example | What it's for |
|---|---|---|---|
| `payer_name` | **Required** | `Meridian Mutual` | The insurer. Rows with the same payer are learned together. |
| `payer_id` | Optional | `MRDN1` | Keeps payers apart when names vary. |
| `paid_date` | **Required** | `2026-03-10` | Check or EFT date. Changes are dated by it. |
| `payment_method` | Optional | `ACH` | ACH, CHK, VCC or NON. |
| `claim_id` | Recommended | `NS26-010825` | Lines with the same claim_id and paid_date form one claim. |
| `payer_claim_id` | Optional | `MR260412065402` | The payer's claim number, shown on evidence rows. |
| `claim_status` | Optional | `1` | 1 processed, 4 denied, 22 reversal, or words such as *paid*, *denied*, *reversed*. |
| `date_of_service` | Recommended | `2026-02-10` | Needed for days to pay and fee schedule changes. |
| `procedure_code` | **Required** | `97110` | CPT or HCPCS. Blank for a claim-level row. |
| `modifiers` | Optional | `GP` | Several separated by spaces or semicolons; `modifier_1` to `modifier_4` columns are combined. |
| `units` | Optional | `2` | Blank means 1. Allowed amounts are compared per unit. |
| `billed` | **Required** | `186.00` | Charge for the line. |
| `allowed` | Optional | `132.06` | If blank, worked out as paid plus patient responsibility. |
| `paid` | **Required** | `105.65` | What the payer paid: `0` for a denial. |
| `adjustments` | Recommended | `CO-45 99.94; PR-2 26.41` | Group and reason codes with amounts. A code without an amount gets the unpaid balance. This is what denial alerts are built from. |
| `remarks` | Optional | `M15` | Remark codes (RARC), separated by semicolons. |

You rarely need to rename anything. Column order doesn't matter, and common export headers are recognized (`Payer`, `Check Date`, `CPT`, `Charge Amount`, `Paid Amount`, `CARC`, `Modifier 1` and many more). Comma, semicolon, tab and pipe separated files all work, as do dates like `2026-03-10`, `03/10/2026`, `10-Mar-2026` or Excel serial numbers, and amounts like `$1,250.00` or `(10.00)`. Rows that can't be read are skipped and listed under *Reading notes* on the Data page.

Already have 835s and want a spreadsheet? `payer-drift convert --data ./remits` writes them out in this template, one row per service line.

### The fee schedule

Download it from the Underpayments or Data page, run `payer-drift template --contract`, or copy [`examples/contract-template.csv`](examples/contract-template.csv). Drop it with your remittances, or on its own once they're loaded.

| Column | Needed | Example | What it's for |
|---|---|---|---|
| `payer_name` | **Required**, or `payer_id` | `Meridian Mutual` | Matched to the payers in your remittances by ID, then by name. |
| `payer_id` | Optional | `MRDN1` | The payer ID on the 835. |
| `procedure_code` | **Required** | `97110` | CPT or HCPCS. |
| `modifiers` | Optional | `26` | Only modifiers that change the price count: 26, TC, 50, 52, 53, 62, 73, 74, 80, 81, 82, AS, CQ and CO. Blank is the global rate. |
| `rate` | **Required** | `37.17` | Allowed amount per unit. |
| `effective_from` | Recommended | `2026-07-01` | First date of service the rate applies to. |
| `effective_to` | Optional | `2027-06-30` | Last date of service. Blank while the rate is current. |
| `notes` | Optional | `2026 renewal` | For your reference. |

When a rate changes, add a row with the date it starts. Headers such as `CPT`, `HCPCS`, `Contract Rate`, `Allowed`, `Fee Schedule`, `Start Date` and `End Date` are recognized, and a schedule added later replaces matching rows of an earlier one.

### Without a server

```bash
payer-drift scan --data ./remits
```

Prints the alerts to the terminal (`--json` for machine-readable output, `NO_COLOR` respected).

```bash
payer-drift rules --data ./remits
```

Prints each payer's denial rules with the evidence and the fix (`--json` too).

```bash
payer-drift underpaid --data ./remits --contract fees.csv --csv underpaid.csv
```

Prints the underpayments by cause with the claims owed the most (`--all` for every claim, `--json` too), and writes every underpaid line to a CSV for the payer.

```bash
payer-drift check outgoing.837 --data ./remits --strict
```

Checks claims before you send them (837s or claims CSVs, several at once), lists the ones to fix, and with `--strict` exits with status 1 if any is likely denied or at risk. `--fixed corrected.837` (a folder for several files) writes the batch with the routine fixes made and checks it again; `--strict` then applies to the corrected batch.

```bash
payer-drift match --data ./remits --sent ./claims-sent --csv follow-up.csv
```

Matches the claims you sent with the remittances that answer them, prints the batches and claims never answered, the lines left off and the lines paid as another code (`--all` for every claim, `--json` too), and writes the lines of every claim to follow up to a CSV.

```bash
payer-drift export --data ./remits --out report.html
```

Writes the full dashboard as one self-contained HTML file (fonts, styles and data inlined) that you can email or archive.

## How it learns

For every payer, Payer Drift builds time series from the remittances and looks for the single date where the series is best explained as two different regimes:

| Signal | Series | Test |
|---|---|---|
| **Denials and adjustments** | Share of lines carrying each reason code, per payer × procedure × CARC and per payer × CARC, by remittance date | Bernoulli likelihood-ratio change point |
| **New denial codes** | Same series, where the payer had never used that code for that procedure | Bernoulli change point, flagged as new |
| **Allowed amounts** | Allowed per unit, per payer × procedure, by date of service | Gaussian mean shift, robust sigma |
| **Payment speed** | Log days from service to payment, per payer, by payment date | Gaussian mean shift, robust sigma |

Then:

1. **Binary segmentation** finds up to three changes per series, so a spike that later reverts becomes one *resolved* episode with a start and an end date.
2. **Significance**: every candidate split is corrected for the number of dates tried (Bonferroni), and must also clear practical thresholds: enough lines after the change, a minimum effect size, and at least three weeks of evidence.
3. **Rollup**: when a reason code jumps across many procedures at once, it's reported once at payer level rather than as many small alerts. If one procedure explains most of the excess, it's reported for that procedure instead.
4. **Sizing**: impact is the excess denied (or underpaid) dollars per month against the learned normal, or the extra A/R held for slowdowns.
5. **Explaining**: co-billed procedures, modifier usage, the same code at other payers and remark codes on the affected lines are checked to suggest a cause.

Routine adjustments are ignored as signals: contractual write-offs (CO-45), deductible, coinsurance and copay (PR-1/2/3), sequestration (CO-253) and prior-payer adjustments (OA-23).

The baseline is learned from history **before** any active change, so a drift that has run for months does not leak into the payer's "normal".

### Rule mining

For each payer and each denial reason it uses at least 8 times, on first decisions only:

1. **Window.** If a detected drift changed how the payer uses that reason, only lines from the change on are used (and the rule says *Since March 3*). An episode that ended starts the window after it, so a fixed glitch doesn't become a rule.
2. **Candidates.** Conditions common among the denied lines: the code or code family, each other code on the claim, each modifier present, common modifiers missing (59 and its X variants count as one), units of at least 2 to 12, and 60 to 365 days to decision. Every rule names what is denied (a code, a family or any service) plus up to two conditions, and every combination is counted over bitsets of the payer's lines.
3. **Tests.** A rule must explain at least 8 denials, be denied at least 25% of the time and at least 3× the payer's usual rate for that reason, and pass a likelihood-ratio test corrected for every combination tried. Each added condition must separate: the lines it leaves out must be denied clearly less often, so a rule never carries a condition that doesn't matter.
4. **Choice.** Greedy cover picks up to three rules per reason by excess denials explained, each covering denials the earlier ones don't. A rule takes one more condition when that keeps nearly all its denials and sharpens it (usually the missing modifier, which is then the fix). Patterns not seen in 120 days are dropped.
5. **Context.** The same conditions at other payers, the payer's other lines for the same code, the version that gets paid, and the dollar value of the denials at the payer's median allowed per unit.

On the demo, the five planted rules are found with their exact conditions on every seed in the tests, and nothing else is.

### 835 parsing

- Delimiters are read from the ISA header, so non-standard element, component and segment separators work.
- Reads BPR (payment date and method), TRN, DTM\*405, N1\*PR / N1\*PE, REF\*2U, CLP, CAS (claim and line level), SVC, DTM\*472/150/050/232, AMT\*B6 and LQ\*HE.
- Reversals and corrections (CLP02 = 22) and predetermination claims are left out of the baseline.
- A claim the payer decides again (a resubmission or appeal: the same claim number, payer and service on a later remittance) becomes the outcome of the first denial and is left out of the baseline, so a wave of appeals doesn't look like a payer change.
- Claim-level adjustments are spread across the claim's lines; claims without service lines are kept at claim level.

## Privacy

Remittances contain PHI. Payer Drift is built to keep it where it is:

- **It never reads patient names or member IDs.** The NM1\*QC and NM1\*IL segments are skipped by the parser, so they never reach memory, the dashboard or an export. In an 837, only the payer, claim and batch numbers, dates and service lines are read: names, member IDs, addresses and diagnoses are skipped. In a 277CA, only the sender, claim and trace numbers, statuses, dates and charges are read. Claims being checked aren't kept; claims sent are kept in memory, like remittances, to match them.
- **Everything runs locally.** The server binds to `127.0.0.1` by default and warns if you bind anything else. There is no telemetry, no CDN and no external request: fonts, scripts and styles are compiled into the binary.
- **Minimal storage.** Remittance data lives in memory for the life of the process. The only file it writes on its own is the worklist (statuses, assignees and notes, keyed by claim number) when you work denials on your own data; `--no-save` keeps that in the browser instead. Notes are whatever you type, so treat the file like your other billing records. Nothing else is written unless you ask for an `export`.
- **The local server only answers its own page.** It refuses requests whose Host isn't `127.0.0.1`, `localhost` or `[::1]` (so a website can't reach it through DNS rebinding), and changes must come from the same origin as JSON.
- **In the live demo, files stay in the browser.** The Rust engine is compiled to a WebAssembly module with no imports: it can't open a connection, and the page sends nothing anywhere. Files are read in the tab and forgotten when you close or reload it. Worklist statuses and notes are kept in the browser's local storage on your device; *Appeal windows → Clear saved work* removes them.
- **The UI treats all file content as untrusted** (text-only DOM writes, a strict Content-Security-Policy).

Claim numbers and payer claim numbers do appear in the evidence tables, since that's what your team needs to act.

## The dashboard

- **Overview**: revenue at risk each month and where it comes from, the denials waiting to be worked, the underpayments to recover and the claims never answered, active and resolved drifts, a timeline of every onset by payer, and a feed you can filter by status, payer or free text.
- **Drift detail**: the full explanation above, with *Acknowledge* (remembered in your browser), *Copy brief* for an email or ticket, and *CSV* of affected claims.
- **Worklist**: every denial with its cause, team, deadline, likely recovery and outcome, and a panel to work it (above).
- **Rules**: why each payer denies, with the evidence, the fix, payments at stake and links to the matching denials (above).
- **Underpayments**: paid lines held to your contract or the payer's usual rate, grouped by cause, with the claims to send back and the request to send with them (above).
- **Claims sent**: every claim sent matched with its acknowledgments and its answer, the batches and claims rejected or never answered, lines left off or paid as another code, each claim's way from sending to a decision, each payer's time to answer and the filing limit on what's waiting (above).
- **Check claims**: drop an 837 or a claims CSV, or type one claim, and see which lines will be denied, why, the payment at risk and the fix (above).
- **Analytics**: paid, clean claim and denial rates, days to pay and recoveries by month, payer and code, against the months before (above).
- **Payers**: each payer's learned fingerprint (denial rate, days to pay, paid to billed, payment rhythm and method) and a stability score.
- **Payer profile**: learned normal against recent behavior for every procedure, weekly payments, adjustment reasons then and now, the payer's denial rules, its underpayments and its claims sent.
- **Data & method**: drop files or a whole folder, download the CSV, fee schedule and claims templates, the files loaded with any reading notes, and the method in plain language.

Dark and light themes that follow your system (press `t` to switch), a command palette (`⌘K` / `Ctrl K`) that also finds claims by number, `/` to search, `j` / `k` to move through alerts and denials (`Enter` opens one, `x` selects it, `Esc` closes), keyboard-navigable charts, and layouts from phone to ultrawide. It respects reduced motion, high-contrast mode and printing.

## CLI

```text
payer-drift serve   [--data PATH ...] [--demo] [--host 127.0.0.1] [--port 7835] [--worklist FILE | --no-save]
payer-drift scan    [--data PATH ...] [--demo] [--json]
payer-drift rules   [--data PATH ...] [--demo] [--json]   # why each payer denies, and the fix
payer-drift underpaid [--data PATH ...] [--contract FILE ...] [--all] [--json] [--csv FILE]  # paid below the contract
payer-drift match   [--data PATH ...] [--sent FILE ...] [--all] [--json] [--csv FILE]  # claims sent, rejected or never answered
payer-drift check   [CLAIMS ...] [--data PATH ...] [--all] [--json] [--strict]  # claims to send, before you send them
                    [--filing-days DAYS] [--filing PAYER=DAYS ...] [--worklist FILE] [--fixed PATH]
payer-drift export  [--data PATH ...] [--demo] [--out payer-drift-report.html]
payer-drift demo    [--out demo-835] [--csv | --claims | --contract | --sent | --acks]  # the synthetic practice as .835 files or one CSV, its next batch as an 837, its fee schedule, every claim it sent, or their 999s and 277CAs
payer-drift convert --data PATH [--out remittance-lines.csv]  # 835s to the CSV template
payer-drift template [--out payer-drift-template.csv] [--claims | --contract]  # a template with example rows: remittances, claims to check or a fee schedule
```

`--data` takes files or folders, 835s, CSVs, fee schedules, claims sent and acknowledgments alike, and can be repeated. `underpaid --contract` adds fee schedules and `match --sent` claims sent and their 999s and 277CAs (with the demo, in place of its own). `check` takes the claims to check as arguments (837P, 837I or claims CSVs); without any, it checks the demo practice's next batch.

Without `--data`, commands use the synthetic demo practice.

`serve` saves the worklist to `payer-drift-worklist.json` in the current folder once your own files are loaded. `--worklist FILE` saves somewhere else (for the demo too), and `--no-save` keeps it in the browser only.

The server also exposes `GET /api/report` (the full report as JSON, worklist, rules, underpayments, claims matching and analytics included), `POST /api/ingest?name=FILE` (raw 835, CSV, fee schedule, 837 of claims sent, 999 or 277CA), `POST /api/check` (claims to check, as JSON `[{"name": "FILE", "text": "..."}]`, or `{"files": [...], "filing": {"filing_days": 90, "payer_filing": {"PAYER_ID": 180}}}` to set the filing limits; without them, the worklist's saved ones; each finding lists its fixes), `POST /api/fix` (fixes to make, as JSON `[{"name": "FILE", "text": "...", "edits": [{"claim": 0, "id": "CLAIM-ID", "ops": [{"op": "add_modifier", "line": 0, "modifier": "25"}]}]}]`; returns each corrected file with what changed and what was held back), `GET` and `POST /api/worklist` (saved statuses, assignees, notes, appeal windows and filing limits; post `{"items": {"KEY": {...} | null}, "settings": {...}}` as JSON) and `GET /healthz`.

## Project layout

```text
src/
  x12.rs       X12 tokenizer: ISA delimiter detection, segments, components
  era.rs       835 parser into remittances, claims, services and adjustments
  csv.rs       CSV template: column guide, header aliases, parser and 835-to-CSV writer
  ingest.rs    File discovery and format sniffing (835, CSV, fee schedule, claims sent or acknowledgments), duplicates read once
  model.rs     Normalized dataset: interned payers and codes, one row per service line
  stats.rs     Change-point math: Bernoulli and Gaussian splits, segmentation, p-values
  detect.rs    Drift detection, episodes, rollup, sizing, explanations
  report.rs    Payer profiles, KPIs and the JSON report the UI renders
  worklist.rs  Denials to work: causes, outcomes from later remittances, recovery estimates
  rules.rs     Rule mining: why each payer denies, with evidence and the fix
  contract.rs  Fee schedules: reader, header aliases, payer matching and rate lookup by date and modifier
  underpay.rs  Underpayments: each paid line against the contract or the payer's usual rate, grouped by cause
  claims.rs    Claims to send: 837P/837I and claims CSV reader, 837 writer for the demo
  check.rs     Claim check: each line against rules, drifts, history and fee schedules
  fix.rs       Fixes made in the file: modifiers, units, lines, references, frequency codes, holds
  ack.rs       999 and 277CA reader: batch syntax errors, claim statuses and their meaning
  matching.rs  Claims sent matched with their acknowledgments and answers: rejections, time to answer per payer, lost batches, lines left off or recoded
  analytics.rs Monthly aggregates per payer: paid, clean and denial rates, days to pay, causes and codes
  workstate.rs Saved statuses, assignees, notes, appeal windows and filing limits
  codes.rs     CARC, RARC and procedure descriptions, denial causes and the action playbooks
  synth.rs     Deterministic generator for the fictional demo practice
  server.rs    Axum server: embedded assets, report and worklist API, request guard
  main.rs      CLI
wasm/          The engine as a WebAssembly module for the browser (no JS glue, C ABI)
ui/            Dashboard: vanilla JS and CSS, no build step, embedded at compile time
tests/         End-to-end detection tests against the planted changes
examples/      The CSV, fee schedule and claims templates, one sample 835 and the demo's sample 837 batch
scripts/       Static site build and a Node smoke test for the WebAssembly engine
docs/          The live demo (index.html and engine.wasm) and screenshots
```

## Development

```bash
cargo test
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

The end-to-end tests in [`tests/demo.rs`](tests/demo.rs) generate the demo practice from four seeds and check that every planted change is found near its true date and nothing else is flagged, that the worklist tracks paid and re-denied resubmissions and links denials to the drift that caused them, that rule mining finds the five planted payer rules with their exact conditions and nothing else, that the underpayment check finds the four planted underpayments (against the fee schedule, and against usual rates without it), every Meridian and Aurora line paid at the wrong rate and every line Cobalt paid as another code, and nothing else, that the claim check flags every planted problem in the sample 837 batch (each rule, the duplicate, the resend, the new code, the unknown payer, the correction of a rejected claim, the resend of the rejected batch and the second copy of a claim still being decided, the visit past its filing limit and the one close to it), clears the corrected claim and the resend of the lost batch, reads every acknowledgment case, a void, a missing or wrong payer claim number and claims sent without acknowledgments included, and holds lines to the filing limits (the default, a payer's own, the last day, a first submission sent in time, and no limit for a claim already on file), that the fixes are made in the file (the routine ones, then every suggested fix with a prior authorization number, in an 837 and a claims CSV) with the control counts, loop numbers and claim totals kept right, nothing else changed and nothing left to fix when the batch is checked again, that claims matching finds the batch the 999 rejected, exactly the claims Meridian rejected and never resent (and counts the ones resent), the lost batch the clearinghouse forwarded but Aurora never acknowledged, exactly the planted unanswered claims, each accepted by its payer, Tidewater's missing lines and Cobalt's recoded lines on three seeds and nothing else, and that the analytics add up to the remittances.

The UI is plain ES modules and CSS in [`ui/`](ui), compiled into the binary with `include_str!`. Edit and `cargo run` again; there is no JavaScript toolchain.

**Live demo on GitHub Pages:** `docs/` holds a static export of the demo plus `engine.wasm`, the browser engine. Rebuild both with:

```bash
./scripts/build-site.sh
```

It needs the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`) and Node for the smoke test. To publish, turn on Pages for the `docs/` folder of `main` in the repository settings.

## Demo data

Everything in the demo is synthetic: the practice, the six payers, the claims and the identifiers. Payer names are invented and do not refer to real insurers. Bank routing numbers, tax IDs and the NPI are placeholders.

## License

[MIT](LICENSE). Fonts: [Geist and Geist Mono](https://github.com/vercel/geist-font) and [Instrument Serif](https://github.com/Instrument/instrument-serif), both under the SIL Open Font License (see [`ui/fonts`](ui/fonts)).

This is not medical billing or legal advice. Check alerts against your payer contracts before acting.
