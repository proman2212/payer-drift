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
        "5" => "Procedure code or bill type inconsistent with the place of service",
        "6" => "Procedure inconsistent with the patient's age",
        "7" => "Procedure inconsistent with the patient's gender",
        "8" => "Procedure code inconsistent with the provider type or specialty",
        "9" => "Diagnosis inconsistent with the patient's age",
        "10" => "Diagnosis inconsistent with the patient's gender",
        "11" => "Diagnosis inconsistent with the procedure",
        "15" => "Authorization number missing, invalid or not for this service or provider",
        "16" => "Claim or service lacks information or has billing errors",
        "18" => "Exact duplicate claim or service",
        "24" => "Covered under a capitation agreement or managed care plan",
        "22" => "May be covered by another payer (coordination of benefits)",
        "23" => "Impact of prior payer adjudication",
        "26" => "Expenses incurred before coverage",
        "27" => "Expenses incurred after coverage terminated",
        "29" => "Time limit for filing has expired",
        "31" => "Patient cannot be identified as an insured of this payer",
        "32" => "Patient is not an eligible dependent",
        "33" => "Insured has no dependent coverage",
        "35" => "Lifetime benefit maximum reached",
        "38" => "Services not provided or authorized by designated providers",
        "39" => "Services denied when authorization was requested",
        "40" => "Charges do not meet the requirements for emergency or urgent care",
        "42" => "Charges exceed the maximum allowable amount",
        "45" => "Charge exceeds fee schedule or contracted amount",
        "49" => "Routine or preventive service not covered",
        "50" => "Not deemed a medical necessity by the payer",
        "52" => "Referring, prescribing or rendering provider not eligible",
        "55" => "Procedure or treatment considered experimental or investigational",
        "56" => "Procedure or treatment not shown to be effective",
        "59" => "Processed under multiple or concurrent procedure rules",
        "62" => "Precertification or authorization absent or exceeded",
        "94" => "Processed in excess of charges",
        "96" => "Non-covered charge(s)",
        "97" => "Benefit included in the payment for another service already adjudicated",
        "109" => "Not covered by this payer or contractor",
        "119" => "Benefit maximum for this period or occurrence reached",
        "125" => "Submission or billing error",
        "131" => "Claim-specific negotiated discount",
        "140" => "Patient's health ID number and name do not match",
        "144" => "Incentive adjustment",
        "146" => "Diagnosis invalid for the date of service",
        "149" => "Lifetime benefit maximum reached for this service",
        "150" => "Information submitted does not support this level of service",
        "151" => "Information submitted does not support this many services or this frequency",
        "152" => "Information submitted does not support this length of service",
        "167" => "Diagnosis is not covered",
        "170" => "Not paid when performed or billed by this type of provider",
        "177" => "Patient has not met the plan's eligibility requirements",
        "181" => "Procedure code invalid on the date of service",
        "182" => "Modifier invalid on the date of service",
        "185" => "Rendering provider not eligible to perform the service billed",
        "189" => "Unlisted code billed when a specific code exists",
        "197" => "Precertification, authorization or notification absent",
        "198" => "Precertification or authorization exceeded",
        "200" => "Expenses incurred during a lapse in coverage",
        "204" => "Service not covered under the patient's current benefit plan",
        "226" => "Information requested from the provider was not provided",
        "227" => "Information requested from the patient was not provided",
        "231" => "Mutually exclusive procedures cannot be done on the same day",
        "234" => "Procedure is not paid separately",
        "236" => "Procedure combination not compatible on the same day (NCCI)",
        "237" => "Legislated or regulatory penalty",
        "242" => "Services not provided by network or primary care providers",
        "243" => "Services not authorized by network or primary care providers",
        "251" => "Attachment or documentation received was incomplete",
        "252" => "An attachment or other documentation is required",
        "253" => "Sequestration: reduction of federal payment",
        "288" => "Referral absent",
        "B7" => "Provider not certified or eligible to be paid for this service on this date",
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
        "N20" => "Service not payable with other service rendered on the same date",
        "N130" => "Consult plan benefit documents for restrictions on this service",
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

/// A root cause for denials: who usually owns it, what to do next and how
/// often that kind of denial is recovered when worked. The recovery rate is
/// a default for practices with no history yet; the worklist blends it with
/// what the practice's own remittances show.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct DenialCategory {
    pub id: &'static str,
    pub label: &'static str,
    pub team: &'static str,
    /// appeal, correct, redirect, patient or review
    pub kind: &'static str,
    pub action: &'static str,
    pub detail: &'static str,
    pub base: f64,
}

pub const CATEGORIES: &[DenialCategory] = &[
    DenialCategory {
        id: "auth",
        label: "Authorization",
        team: "Front desk",
        kind: "appeal",
        action: "Get retro-authorization, then appeal",
        detail: "Check whether the payer allows retro-authorization for this service. Put the authorization number on a corrected claim or attach it to the appeal, and add an authorization check for this payer and code at scheduling.",
        base: 0.40,
    },
    DenialCategory {
        id: "eligibility",
        label: "Eligibility",
        team: "Front desk",
        kind: "redirect",
        action: "Verify coverage and bill the right payer",
        detail: "Run an eligibility check for the date of service. If another plan was active, bill it; if no coverage was active, bill the patient.",
        base: 0.35,
    },
    DenialCategory {
        id: "cob",
        label: "Coordination of benefits",
        team: "Billing",
        kind: "redirect",
        action: "Fix the payer order and resubmit",
        detail: "Confirm which plan was primary on the date of service, update the patient's coverage order, and resubmit with the other payer's EOB.",
        base: 0.55,
    },
    DenialCategory {
        id: "coding",
        label: "Coding and bundling",
        team: "Coding",
        kind: "correct",
        action: "Correct the coding and resubmit",
        detail: "Check modifiers and code pairs against the payer's edits (NCCI for bundling). Send a corrected claim, or appeal with notes showing the service was distinct.",
        base: 0.50,
    },
    DenialCategory {
        id: "info",
        label: "Missing information",
        team: "Billing",
        kind: "correct",
        action: "Fix the missing field and resubmit",
        detail: "The remark codes name the missing or invalid element. Correct it at the source and resubmit; this is a correction, not an appeal.",
        base: 0.70,
    },
    DenialCategory {
        id: "necessity",
        label: "Medical necessity",
        team: "Clinical",
        kind: "appeal",
        action: "Appeal with clinical documentation",
        detail: "Pull the plan of care and visit notes, compare them with the payer's medical policy, and appeal where the documentation supports the service.",
        base: 0.40,
    },
    DenialCategory {
        id: "noncovered",
        label: "Not covered",
        team: "Front desk",
        kind: "patient",
        action: "Bill the patient if a waiver was signed",
        detail: "The plan does not cover this service. If the patient signed a waiver or financial agreement before the visit, bill them; otherwise write it off and add a benefits check for this service.",
        base: 0.15,
    },
    DenialCategory {
        id: "limits",
        label: "Benefit limit",
        team: "Front desk",
        kind: "patient",
        action: "Check the visit count, then bill secondary or patient",
        detail: "The plan's limit for this service was reached. Confirm the count, bill any secondary coverage, then the patient where they agreed to pay.",
        base: 0.20,
    },
    DenialCategory {
        id: "timely",
        label: "Timely filing",
        team: "Billing",
        kind: "appeal",
        action: "Appeal with proof of timely filing",
        detail: "Find the clearinghouse acceptance report for the original submission and appeal with it. Without proof, this is usually a write-off.",
        base: 0.15,
    },
    DenialCategory {
        id: "duplicate",
        label: "Duplicate",
        team: "Billing",
        kind: "review",
        action: "Check whether the original was paid",
        detail: "Usually the original claim was already paid and nothing more is owed. If it was not, resubmit as a corrected claim rather than a new one.",
        base: 0.05,
    },
    DenialCategory {
        id: "provider",
        label: "Provider enrollment",
        team: "Credentialing",
        kind: "appeal",
        action: "Check enrollment and network status",
        detail: "Confirm the rendering provider was enrolled and in network with this payer on the date of service, then ask for reprocessing or appeal.",
        base: 0.30,
    },
    DenialCategory {
        id: "other",
        label: "Other",
        team: "Billing",
        kind: "review",
        action: "Read the remark codes and decide",
        detail: "Read the remark codes and the payer's notes to decide whether to correct, appeal or write off.",
        base: 0.30,
    },
];

pub fn category(id: &str) -> &'static DenialCategory {
    CATEGORIES
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&CATEGORIES[CATEGORIES.len() - 1])
}

/// The root cause of a denial reason, or `None` when the adjustment is a
/// pricing or cost-sharing mechanic rather than a denial.
pub fn denial_category(group: &str, reason: &str) -> Option<&'static DenialCategory> {
    if group == "CR" || is_routine(group, reason) {
        return None;
    }
    let id = match reason {
        // Cost sharing and pricing: not denials.
        "1" | "2" | "3" | "42" | "45" | "59" | "66" | "94" | "100" | "104" | "131" | "144"
        | "237" | "253" => return None,
        "15" | "39" | "62" | "197" | "198" | "243" | "288" => "auth",
        "24" | "26" | "27" | "31" | "32" | "33" | "109" | "140" | "177" | "200" => "eligibility",
        "22" | "23" => "cob",
        "4" | "5" | "6" | "7" | "9" | "10" | "11" | "40" | "97" | "146" | "181" | "182" | "189"
        | "231" | "234" | "236" => "coding",
        "16" | "125" | "226" | "227" | "251" | "252" => "info",
        "50" | "55" | "56" | "150" | "151" | "152" | "167" => "necessity",
        "49" | "96" | "204" => "noncovered",
        "35" | "119" | "149" => "limits",
        "29" => "timely",
        "18" => "duplicate",
        "8" | "38" | "52" | "170" | "171" | "172" | "185" | "242" | "B7" => "provider",
        _ => "other",
    };
    Some(category(id))
}
