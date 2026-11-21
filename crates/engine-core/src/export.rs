// ============================================================
// EXPORT.RS
// ============================================================
//
// Transforme les structures Rust en fichiers JSON
//

use rhai::Dynamic;

use serde_json;

use std::error::Error;
use std::fs;

use crate::models::{
    FrameData,
    SimulationReport,
};

// Export des frames
pub fn export_frames(
    frames: &[FrameData],
) -> Result<(), Box<dyn Error>> {

    let json = serde_json::to_string_pretty(
        frames
    )?;

    fs::write(
        "frames.json",
        json
    )?;

    Ok(())
}


// Export du rapport final
pub fn export_report(
    frames: &[FrameData],
    score: Dynamic,
) -> Result<(), Box<dyn Error>> {

    let report = SimulationReport {

        status: "completed".to_string(),

        score,

        total_frames: frames.len(),

        frames: frames.to_vec(),

    };


    let json = serde_json::to_string_pretty(
        &report
    )?;


    fs::write(
        "simulation_report.json",
        json
    )?;


    println!(
        "Simulation terminée avec succès ({} frames générées).",
        report.total_frames
    );

    Ok(())
}
