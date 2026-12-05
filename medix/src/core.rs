//! Core Domain Logic for medix (Zero UI Dependencies)
//! Clean-room implementation under PolyForm Noncommercial 1.0.0 license

use serde::{Deserialize, Serialize};

/// Printed before any interaction output.
///
/// The three rules in `check_drug_conflicts` were written from memory, not
/// transcribed from a source, and nothing records where they came from. A short
/// list of uncited interactions presented as an engine is the most dangerous
/// thing this tool could imply, so it says what it is every time.
pub const UNVERIFIED_NOTICE: &str =
    "Unverified sample data, not clinical guidance. These three rules were not \
     transcribed from any cited source. Real interactions depend on dose, route, \
     duration, comorbidity and the patient. Do not use this to check a prescription.";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabInvestigation {
    pub code: String,
    pub name: String,
    pub department: String,
    pub sample_type: String,
    pub standard_range: String,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrugConflictRule {
    pub drug_a: String,
    pub drug_b: String,
    pub severity: String,
    pub clinical_effect: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GstTaxSummary {
    pub return_type: String,
    pub hsn_code: String,
    pub description: String,
    pub taxable_value: f64,
    pub cgst_rate: f64,
    pub sgst_rate: f64,
    pub igst_rate: f64,
    pub total_tax: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct PatientAdmissionRecord {
    pub admission_id: String,
    pub patient_name: String,
    pub age: u32,
    pub gender: String,
    pub ward: String,
    pub bed_number: String,
    pub provisional_diagnosis: String,
    pub attending_physician: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccreditationItem {
    pub chapter: String,
    pub standard_code: String,
    pub description: String,
    pub department: String,
    pub compliant: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MedixClinicalReport {
    pub total_investigations: usize,
    pub active_conflict_rules: usize,
    pub lab_panels: Vec<LabInvestigation>,
    pub conflict_rules: Vec<DrugConflictRule>,
    pub gst_summary: GstTaxSummary,
    pub accreditation_items: Vec<AccreditationItem>,
}

pub fn get_lab_investigations() -> Vec<LabInvestigation> {
    vec![
        // Biochemistry
        LabInvestigation { code: "BIO-01".into(), name: "Serum Bilirubin (Total & Direct)".into(), department: "Biochemistry".into(), sample_type: "Serum / Clot Blood".into(), standard_range: "0.2 - 1.2".into(), unit: "mg/dL".into() },
        LabInvestigation { code: "BIO-02".into(), name: "SGPT / ALT".into(), department: "Biochemistry".into(), sample_type: "Serum / Clot Blood".into(), standard_range: "7 - 56".into(), unit: "U/L".into() },
        LabInvestigation { code: "BIO-03".into(), name: "Serum Creatinine".into(), department: "Biochemistry".into(), sample_type: "Serum / Clot Blood".into(), standard_range: "0.6 - 1.2".into(), unit: "mg/dL".into() },
        LabInvestigation { code: "BIO-04".into(), name: "HbA1c Glycated Hemoglobin".into(), department: "Biochemistry".into(), sample_type: "Whole Blood EDTA".into(), standard_range: "4.0 - 5.6".into(), unit: "%".into() },
        // Hematology
        LabInvestigation { code: "HEM-01".into(), name: "Hemoglobin (Hb)".into(), department: "Hematology".into(), sample_type: "Whole Blood EDTA".into(), standard_range: "13.5 - 17.5".into(), unit: "g/dL".into() },
        LabInvestigation { code: "HEM-02".into(), name: "Total Leukocyte Count (TLC)".into(), department: "Hematology".into(), sample_type: "Whole Blood EDTA".into(), standard_range: "4,000 - 11,000".into(), unit: "/cumm".into() },
        LabInvestigation { code: "HEM-03".into(), name: "Platelet Count".into(), department: "Hematology".into(), sample_type: "Whole Blood EDTA".into(), standard_range: "150,000 - 450,000".into(), unit: "/cumm".into() },
        // Bacteriology & Microbiology
        LabInvestigation { code: "BAC-01".into(), name: "Urine Routine & Microscopic".into(), department: "Bacteriology".into(), sample_type: "Clean Catch Urine".into(), standard_range: "Pus cells: 0-5".into(), unit: "/HPF".into() },
        LabInvestigation { code: "BAC-02".into(), name: "Urine Culture & Sensitivity".into(), department: "Bacteriology".into(), sample_type: "Midstream Sterile Urine".into(), standard_range: "< 10^5 CFU/mL".into(), unit: "CFU/mL".into() },
        LabInvestigation { code: "BAC-03".into(), name: "Sputum for Acid Fast Bacilli (AFB)".into(), department: "Bacteriology".into(), sample_type: "Early Morning Sputum".into(), standard_range: "Negative".into(), unit: "visual".into() },
        // Endocrinology
        LabInvestigation { code: "END-01".into(), name: "Thyroid Stimulating Hormone (TSH)".into(), department: "Endocrinology".into(), sample_type: "Serum / Clot Blood".into(), standard_range: "0.4 - 4.0".into(), unit: "uIU/mL".into() },
    ]
}

pub fn check_drug_conflicts(prescribed_drugs: &[String]) -> Vec<DrugConflictRule> {
    let rules = vec![
        DrugConflictRule {
            drug_a: "Warfarin".into(),
            drug_b: "Aspirin".into(),
            severity: "HIGH".into(),
            clinical_effect: "Significantly elevates major gastrointestinal bleeding and hemorrhage risk".into(),
            recommendation: "Avoid concomitant use or monitor INR frequently with gastric protection".into(),
        },
        DrugConflictRule {
            drug_a: "ACE Inhibitor (Enalapril)".into(),
            drug_b: "Potassium Supplement".into(),
            severity: "SEVERE".into(),
            clinical_effect: "Severe hyperkalemia leading to cardiac dysrhythmias and arrest".into(),
            recommendation: "Monitor serum electrolytes; discontinue supplemental potassium".into(),
        },
        DrugConflictRule {
            drug_a: "Ciprofloxacin".into(),
            drug_b: "Antacid (Magnesium/Aluminum)".into(),
            severity: "MODERATE".into(),
            clinical_effect: "Chelation reduces fluoroquinolone oral absorption by >85%".into(),
            recommendation: "Administer ciprofloxacin at least 2 hours before or 6 hours after antacids".into(),
        },
    ];

    if prescribed_drugs.is_empty() {
        return rules;
    }

    rules.into_iter().filter(|r| {
        prescribed_drugs.iter().any(|d| d.to_lowercase().contains(&r.drug_a.to_lowercase()))
            && prescribed_drugs.iter().any(|d| d.to_lowercase().contains(&r.drug_b.to_lowercase()))
    }).collect()
}

pub fn get_gst_tax_summary() -> GstTaxSummary {
    GstTaxSummary {
        return_type: "GSTR-1 & GSTR-3B Monthly Return".into(),
        hsn_code: "3004".into(),
        description: "Medicaments consisting of mixed or unmixed products for therapeutic use".into(),
        taxable_value: 2854000.0,
        cgst_rate: 6.0,
        sgst_rate: 6.0,
        igst_rate: 0.0,
        total_tax: 342480.0,
    }
}

pub fn generate_checklist(_standard_level: &str) -> Vec<AccreditationItem> {
    vec![
        AccreditationItem { chapter: "A - Access & Assessment".into(), standard_code: "AAC.1".into(), description: "Services provided are clearly displayed in OPD/IPD".into(), department: "Reception / OPD".into(), compliant: true },
        AccreditationItem { chapter: "B - Care of Patients".into(), standard_code: "COP.2".into(), description: "Standard clinical care protocols documented and followed".into(), department: "Clinical / Nursing".into(), compliant: true },
        AccreditationItem { chapter: "C - Management of Medication".into(), standard_code: "MOM.3".into(), description: "High risk drug storage and reconciliation registered".into(), department: "Pharmacy".into(), compliant: true },
        AccreditationItem { chapter: "D - Patient Rights & Education".into(), standard_code: "PRE.1".into(), description: "Informed consent obtained prior to procedures".into(), department: "Clinical".into(), compliant: true },
        AccreditationItem { chapter: "E - Hospital Infection Control".into(), standard_code: "HIC.2".into(), description: "Biomedical waste segregation per statutory rules".into(), department: "Housekeeping".into(), compliant: true },
    ]
}

pub fn get_clinical_report() -> MedixClinicalReport {
    let lab_panels = get_lab_investigations();
    let conflict_rules = check_drug_conflicts(&[]);
    let gst_summary = get_gst_tax_summary();
    let accreditation_items = generate_checklist("standard");

    MedixClinicalReport {
        total_investigations: lab_panels.len(),
        active_conflict_rules: conflict_rules.len(),
        lab_panels,
        conflict_rules,
        gst_summary,
        accreditation_items,
    }
}
