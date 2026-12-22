//! Reference text for adjustment codes and procedure codes, plus the
//! work-queue playbook attached to each drift.
//!
//! CARC/RARC wording is condensed from the X12 code lists. Procedure labels
//! are plain-language summaries, not CPT descriptors.

pub fn group_label(group: &str) -> &'static str {
    match group {
        "CO" => "Contractual obligation",
        "PR" => "Patient responsibility",
        "OA" => "Other adjustment",
        "PI" => "Payer-initiated reduction",
        "CR" => "Correction / reversal",
        _ => "Adjustment",
    }
}

/// Short CARC description.
pub fn carc_label(reason: &str) -> &'static str {
    match reason {
        "1" => "Deductible amount",
        "2" => "Coinsurance amount",
        "3" => "Co-payment amount",
        "4" => "Procedure code inconsistent with modifier, or required modifier missing",
        "16" => "Claim or service lacks information or has billing errors",
        "18" => "Exact duplicate claim or service",
        "22" => "May be covered by another payer (coordination of benefits)",
        "23" => "Impact of prior payer adjudication",
        "26" => "Expenses incurred before coverage",
        "27" => "Expenses incurred after coverage terminated",
        "29" => "Time limit for filing has expired",
        "45" => "Charge exceeds fee schedule or contracted amount",
        "50" => "Not deemed a medical necessity by the payer",
        "59" => "Processed under multiple or concurrent procedure rules",
        "96" => "Non-covered charge(s)",
        "97" => "Benefit included in the payment for another service already adjudicated",
        "109" => "Not covered by this payer or contractor",
        "119" => "Benefit maximum for this period or occurrence reached",
        "151" => "Information submitted does not support this many services or this frequency",
        "167" => "Diagnosis is not covered",
        "197" => "Precertification, authorization or notification absent",
        "198" => "Precertification or authorization exceeded",
        "204" => "Service not covered under the patient's current benefit plan",
        "236" => "Procedure combination not compatible on the same day (NCCI)",
        "242" => "Services not provided by network or primary care providers",
        "252" => "An attachment or other documentation is required",
        "253" => "Sequestration: reduction of federal payment",
        _ => "Adjustment reason (see X12 CARC list)",
    }
}

/// Short RARC description for the remark codes most often paired with drifts.
pub fn rarc_label(code: &str) -> &'static str {
    match code {
        "M15" => "Separately billed services have been bundled as components of the same procedure",
        "M51" => "Missing, incomplete or invalid procedure code(s)",
        "M62" => "Missing, incomplete or invalid treatment authorization code",
        "M86" => "Service denied because payment already made for same or similar procedure",
        "MA130" => {
            "Claim contains incomplete or invalid information; no appeal rights (unprocessable)"
        }
        "N4" => "Missing, incomplete or invalid prior insurance carrier EOB",
        "N54" => "Claim information is inconsistent with pre-certified or authorized services",
        "N115" => "Decision based on a Local Coverage Determination (LCD)",
        "N290" => "Missing, incomplete or invalid rendering provider identifier",
        "N362" => "The number of days or units exceeds the acceptable maximum",
        "N386" => "Decision based on a National Coverage Determination (NCD)",
        "N657" => "Should be billed with the appropriate code for these services",
        _ => "Remark code (see X12 RARC list)",
    }
}

/// Plain-language label for procedure codes seen in the demo practice.
pub fn procedure_label(code: &str) -> String {
    let s = match code {
        "99202" => "New patient visit, straightforward",
        "99203" => "New patient visit, low complexity",
        "99204" => "New patient visit, moderate complexity",
        "99205" => "New patient visit, high complexity",
        "99212" => "Established visit, straightforward",
        "99213" => "Established visit, low complexity",
        "99214" => "Established visit, moderate complexity",
        "99215" => "Established visit, high complexity",
        "20610" => "Major joint injection or aspiration",
        "20611" => "Major joint injection, ultrasound-guided",
        "J3301" => "Triamcinolone acetonide, per 10 mg",
        "73030" => "Shoulder X-ray, 2+ views",
        "73562" => "Knee X-ray, 3 views",
        "73721" => "MRI lower-extremity joint, no contrast",
        "97161" => "PT evaluation, low complexity",
        "97162" => "PT evaluation, moderate complexity",
        "97110" => "Therapeutic exercise, each 15 min",
        "97112" => "Neuromuscular re-education, each 15 min",
        "97140" => "Manual therapy, each 15 min",
        "97530" => "Therapeutic activities, each 15 min",
        "97035" => "Ultrasound therapy, each 15 min",
        "G0283" => "Electrical stimulation, unattended",
        "ALL" => "All procedure codes",
        _ => "",
    };
    s.to_string()
}

/// Suggested work-queue actions for a reason code.
pub fn playbook(group: &str, reason: &str, code: Option<&str>) -> Vec<String> {
    let code = code.unwrap_or("the affected codes");
    let mut steps: Vec<String> = match reason {
        "97" | "236" | "59" => vec![
            format!("Pull every {code} line denied since onset and check which procedure it was billed alongside on the same date."),
            "Compare against current NCCI procedure-to-procedure edits and the payer's bundling policy bulletin.".into(),
            "Where services were distinct (separate time blocks or body regions), append modifier 59 (or XE, XP, XS, XU) and resubmit as corrected claims.".into(),
            "Appeal clean-documentation cases with treatment notes showing separate, timed services.".into(),
        ],
        "197" | "198" => vec![
            format!("Confirm whether the payer added {code} to its prior-authorization list; check provider bulletins dated near onset."),
            "Add an authorization check for this payer and code to scheduling so new orders are not performed unauthorized.".into(),
            "Request retro-authorization where the payer allows it, then resubmit.".into(),
            "Hold patient billing on these lines until authorization is resolved.".into(),
        ],
        "16" => vec![
            "Read the RARCs on the denied lines: they name the missing or invalid element.".into(),
            "Check whether a clearinghouse, enrollment or payer-ID change landed near onset.".into(),
            "Fix the field at the source (charge entry or claim scrubber rule), then resubmit; CO-16 denials are corrections, not appeals.".into(),
        ],
        "50" | "151" | "119" | "167" => vec![
            format!("Review the payer's current medical-policy and frequency limits for {code}."),
            "Check plan-of-care and progress-note documentation on a sample of denied visits.".into(),
            "Appeal with documentation where medical necessity is supported; add a front-end visit counter where limits apply.".into(),
        ],
        "18" => vec![
            "Check for duplicate submissions from rebills or clearinghouse retries.".into(),
            "Confirm that frequency codes and corrected-claim indicators (7, 8) are used for resubmissions.".into(),
        ],
        "29" => vec![
            "Measure submission lag for this payer and look for held or rejected batches.".into(),
            "Appeal with proof of timely filing (clearinghouse acceptance reports) where available.".into(),
        ],
        "4" => vec![
            format!("Check modifier requirements for {code} with this payer (e.g. GP for therapy, 25 on E/M)."),
            "Add a scrubber edit for the missing or invalid modifier and resubmit corrected claims.".into(),
        ],
        "204" | "96" | "109" => vec![
            "Verify eligibility and benefit coverage for the affected members.".into(),
            "Confirm whether the payer changed plan benefits; update patient-financial-responsibility notices.".into(),
        ],
        _ => vec![
            format!("Sample denied {code} lines since onset and read their remark codes."),
            "Compare to the payer's recent bulletins and contract amendments.".into(),
        ],
    };
    if group == "PR" {
        steps.push("Patient-responsibility shift: update estimates given at check-in.".into());
    }
    steps
}

pub fn playbook_payment_cut(code: &str) -> Vec<String> {
    vec![
        format!("Compare the new allowed amount for {code} with the contracted fee schedule."),
        "Check for a fee-schedule update or contract amendment effective near onset.".into(),
        "If the change is not contractual, open an underpayment dispute with a list of affected claims.".into(),
        "Update the expected-reimbursement table so variance reports stay accurate.".into(),
    ]
}

pub fn playbook_slowdown() -> Vec<String> {
    vec![
        "Check the payer's claim-status portal for pended or backlogged claims.".into(),
        "Confirm that EFT/ERA enrollment and the payee address have not changed.".into(),
        "Raise prompt-pay obligations with the provider-relations contact; many states set interest on late clean claims.".into(),
        "Adjust cash-flow forecasts for the longer cycle.".into(),
    ]
}

pub fn playbook_improvement() -> Vec<String> {
    vec![
        "Confirm the change is durable over the next few remits before relaxing front-end checks."
            .into(),
        "Reprocess or appeal older denials of this type that are still within the appeal window."
            .into(),
    ]
}

/// Codes treated as routine: they describe normal contract and benefit
/// mechanics and are not tracked as denial reasons.
pub fn is_routine(group: &str, reason: &str) -> bool {
    matches!(
        (group, reason),
        ("CO", "45") | ("PR", "1") | ("PR", "2") | ("PR", "3") | ("CO", "253") | ("OA", "23")
    )
}
