// ============================================================
// EXPORT.RS
// ============================================================
//
// Transforme les structures Rust en fichiers JSON
//

use std::error::Error;
use std::fs;
use std::path::Path;

use crate::models::{
    FrameData,
    SimulationReport,
};

// Export des frames
pub fn export_frames(
    out_dir: &Path,
    frames: &[FrameData],
) -> Result<(), Box<dyn Error>> {

    fs::create_dir_all(out_dir)?;

    let json = serde_json::to_string_pretty(frames)?;

    fs::write(out_dir.join("frames.json"), json)?;

    Ok(())
}


// Export du rapport final
pub fn export_report(
    out_dir: &Path,
    frames: &[FrameData],
    score: serde_json::Value,
) -> Result<(), Box<dyn Error>> {

    fs::create_dir_all(out_dir)?;

    let report = SimulationReport {

        status: "completed".to_string(),

        score,

        total_frames: frames.len(),

        frames: frames.to_vec(),
    };

    let json = serde_json::to_string_pretty(&report)?;

    fs::write(out_dir.join("simulation_report.json"), json)?;

    println!(
        "Simulation terminée avec succès ({} frames générées).",
        report.total_frames
    );

    Ok(())
}
