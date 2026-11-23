use rhai::Dynamic;
use serde::Serialize;

// Scène décrite par les scripts Rhai ('render()')
#[derive(Clone, PartialEq)]
pub struct SceneEntity {
    pub id: String,
    pub r#type: String,
    pub x: f64,
    pub y: f64,
    pub fill: String,
    pub stroke: String,
    pub rotation: f64,
}

// Format envoyé à l'interpreteur graphique
#[derive(Serialize, Clone, Default)]
pub struct EntityProps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f64>,
}

// modifications graphiques, calculée par diff.rs
#[derive(Serialize, Clone)]
pub struct FrameChange {
    pub id: String,
    pub action: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<EntityProps>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<EntityProps>,
}

// frame complète
#[derive(Serialize, Clone)]
pub struct FrameData {
    pub frame: usize,
    pub changes: Vec<FrameChange>,
}

// rapport final de simulation
#[derive(Serialize)]
pub struct SimulationReport {
    pub status: String,
    pub score: Dynamic,
    pub total_frames: usize,
    pub frames: Vec<FrameData>,
}
