#![forbid(unsafe_code)]

pub const SPRS_MAX_SCORE: i64 = 110;
pub const SPRS_MIN_SCORE: i64 = -203;
pub const CMMC_POAM_MIN_THRESHOLD: i64 = 88;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlWeight {
    OnePoint,
    ThreePoints,
    FivePoints,
}

impl ControlWeight {
    pub const fn penalty(self) -> i64 {
        match self {
            ControlWeight::OnePoint => 1,
            ControlWeight::ThreePoints => 3,
            ControlWeight::FivePoints => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SprsAssessment {
    pub score: i64,
    pub unmet_5pt_controls: usize,
    pub poam_eligible: bool,
    pub conditional_cert_ready: bool,
}

/// Computes exact DoD NIST SP 800-171 SPRS score (-203..+110) using pure integer math.
pub fn evaluate_sprs(unmet_controls: &[ControlWeight]) -> Option<SprsAssessment> {
    let mut score = SPRS_MAX_SCORE;
    let mut unmet_5pt = 0usize;
    for w in unmet_controls {
        if *w == ControlWeight::FivePoints {
            unmet_5pt = unmet_5pt.saturating_add(1);
        }
        score = score.checked_sub(w.penalty())?;
    }
    if score < SPRS_MIN_SCORE {
        return None;
    }
    let poam_eligible = score >= CMMC_POAM_MIN_THRESHOLD && unmet_5pt == 0;
    let conditional_cert_ready = score == SPRS_MAX_SCORE || poam_eligible;
    Some(SprsAssessment {
        score,
        unmet_5pt_controls: unmet_5pt,
        poam_eligible,
        conditional_cert_ready,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_compliance_110() {
        let res = evaluate_sprs(&[]).unwrap();
        assert_eq!(res.score, 110);
        assert!(res.conditional_cert_ready);
    }

    #[test]
    fn test_poam_eligible_with_3pt_gaps() {
        let gaps = [ControlWeight::ThreePoints; 7]; // 110 - 21 = 89 >= 88, zero 5pt gaps
        let res = evaluate_sprs(&gaps).unwrap();
        assert_eq!(res.score, 89);
        assert!(res.poam_eligible);
        assert!(res.conditional_cert_ready);
    }

    #[test]
    fn test_5pt_gap_blocks_poam() {
        let gaps = [ControlWeight::FivePoints]; // 105 >= 88, but 5pt gap blocks POA&M
        let res = evaluate_sprs(&gaps).unwrap();
        assert_eq!(res.score, 105);
        assert!(!res.poam_eligible);
        assert!(!res.conditional_cert_ready);
    }
}
